//! What holds for the server as a whole: that no value is lost on its way into an
//! answer, that no answer outgrows its limit, and that no message stops it. What it
//! says word for word is in `tests/mcp_conversations.rs`, against the built program.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use super::arguments::LONGEST_TEXT;
use super::catalogue::Catalogue;
use super::connection::Connection;
use super::lines::Line;
use super::page::LARGEST_ANSWER;
use super::tools::TOOLS;
use crate::json::Json;
use crate::json::read::{Members, Value, member, read};
use nkb_app::Clock;
use nkb_core::calendar::Day;
use nkb_core::value::ValueBody;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

#[derive(Debug)]
struct Fixed;

impl Clock for Fixed {
    fn today(&self) -> Day {
        Day::from_civil(2026, 12, 24).expect("a day")
    }
}

type Say = Box<dyn FnMut(String)>;

/// An app that asks and reads the answers. Its clock moves a second with each
/// question, so the limit of questions stays out of the way.
struct App {
    connection: Connection<Say>,
    now: Instant,
}

impl App {
    fn new() -> Self {
        Self::logging(Box::new(drop::<String>))
    }

    /// The same, with somebody reading the log.
    fn logging(log: Say) -> Self {
        let connection = Connection::new(Catalogue::with_clock(Box::new(Fixed)), log);
        let mut app = Self {
            connection,
            now: Instant::now(),
        };
        app.say(br#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#)
            .expect("an answer");
        app
    }

    fn say(&mut self, line: &[u8]) -> Option<String> {
        self.now += Duration::from_secs(1);
        self.connection
            .answer(&Line::Whole(line.to_vec()), self.now)
    }

    /// What a tool answered, as the text the model reads.
    fn call(&mut self, tool: &str, arguments: Json) -> Result<String, String> {
        let message = Json::object([
            ("jsonrpc", Json::text("2.0")),
            ("id", Json::Number(1)),
            ("method", Json::text("tools/call")),
            (
                "params",
                Json::object([("name", Json::text(tool)), ("arguments", arguments)]),
            ),
        ]);
        let answer = self
            .say(message.on_one_line(|_| false).as_bytes())
            .expect("an answer");
        assert!(answer.is_ascii() && !answer.contains('\n'));
        let answer = read(answer.as_bytes()).expect("JSON");
        let result = at(&answer, "result").unwrap_or_else(|| panic!("{tool}: {answer:?}"));
        let Some(Value::Array(content)) = at(result, "content") else {
            panic!("{tool}: {result:?}");
        };
        let text = text(&content[0], "text").to_owned();
        if at(result, "isError").is_some() {
            Err(text)
        } else {
            Ok(text)
        }
    }

    /// Every page of an answer, each held to the largest one allowed.
    fn pages(&mut self, tool: &str, arguments: &[(&str, Json)]) -> Vec<Value> {
        let mut all = Vec::new();
        loop {
            let page = Json::count(all.len() + 1);
            let arguments = arguments.iter().cloned().chain([("page", page)]);
            let answer = self
                .call(tool, Json::object(arguments))
                .unwrap_or_else(|sentence| panic!("{tool}: {sentence}"));
            assert!(
                answer.len() <= LARGEST_ANSWER,
                "{tool} page {}: {} bytes",
                all.len() + 1,
                answer.len()
            );
            all.push(read(answer.as_bytes()).expect("JSON"));
            if number(all.last().expect("a page"), "pages") == all.len() {
                return all;
            }
        }
    }
}

fn at<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    value
        .as_object()
        .and_then(|members: &Members| member(members, name))
}

fn text<'a>(value: &'a Value, name: &str) -> &'a str {
    at(value, name)
        .and_then(Value::as_text)
        .unwrap_or_else(|| panic!("no text {name} in {value:?}"))
}

fn number(value: &Value, name: &str) -> usize {
    match at(value, name) {
        Some(Value::Number(number)) => number.parse().expect("a whole number"),
        other => panic!("no number {name}: {other:?}"),
    }
}

fn list<'a>(value: &'a Value, name: &str) -> &'a [Value] {
    match at(value, name) {
        Some(Value::Array(items)) => items,
        other => panic!("no list {name}: {other:?}"),
    }
}

/// The text of a value the way a model makes it from the answer.
fn made(value: &Value) -> String {
    if let Some(Value::Text(text)) = at(value, "value") {
        return text.clone();
    }
    if at(value, "counterstring_of").is_some() {
        let length = u32::try_from(number(value, "counterstring_of")).expect("a length");
        return ValueBody::Counterstring { length }
            .materialise()
            .expect("a counterstring");
    }
    list(value, "made_of")
        .iter()
        .map(|part| text(part, "text").repeat(number(part, "times")))
        .collect()
}

#[test]
fn every_value_of_every_pack_reaches_the_model_as_the_text_it_is() {
    let catalogue = Catalogue::with_clock(Box::new(Fixed));
    let mut app = App::new();
    let mut seen = 0;
    for pack in catalogue.packs() {
        let pages = app.pages("get_values", &[("pack", Json::text(&pack.id))]);
        let answered: Vec<&Value> = pages.iter().flat_map(|page| list(page, "values")).collect();
        assert_eq!(answered.len(), pack.values.len(), "{}", pack.id);
        for (value, said) in pack.values.iter().zip(answered) {
            assert_eq!(text(said, "id"), value.id);
            let whole = value.definition.on(Fixed.today()).materialise();
            assert_eq!(made(said), whole.expect("it ships"), "{}", value.id);
            seen += 1;
        }
    }
    assert!(seen > 300, "{seen}");
}

#[test]
fn a_kind_of_field_gives_its_own_values_first_and_every_one_that_suits_it() {
    let catalogue = Catalogue::with_clock(Box::new(Fixed));
    let kinds = catalogue.kinds();
    assert!(kinds.len() > 15 && !kinds.iter().any(|kind| kind == "any"));
    let mut app = App::new();
    for kind in &kinds {
        let pages = app.pages("get_values", &[("field", Json::text(kind))]);
        let answered: Vec<(&str, &str)> = pages
            .iter()
            .flat_map(|page| list(page, "values"))
            .map(|value| (text(value, "pack"), text(value, "id")))
            .collect();
        let named = |wanted: &str| {
            catalogue
                .packs()
                .iter()
                .flat_map(|pack| pack.values.iter().map(move |value| (pack, value)))
                .filter(|(pack, value)| pack.fields_of(value).iter().any(|kind| kind == wanted))
                .map(|(pack, value)| (pack.id.as_str(), value.id.as_str()))
                .collect::<BTreeSet<_>>()
        };
        let own = named(kind);
        assert!(!own.is_empty());
        let (first, rest) = answered.split_at(own.len());
        assert_eq!(
            first.iter().copied().collect::<BTreeSet<_>>(),
            own,
            "{kind}"
        );
        let rest: BTreeSet<_> = rest.iter().copied().collect();
        assert_eq!(rest, &named("any") - &own, "{kind}");
    }
    // The first value for an address is one written for addresses alone.
    let page = &app.pages("get_values", &[("field", Json::text("email"))])[0];
    assert_eq!(text(&list(page, "values")[0], "pack"), "emails-urls");
}

#[test]
fn no_answer_about_a_limit_or_a_text_outgrows_the_largest_one() {
    let mut app = App::new();
    let most = Json::Number(100_000);
    for (first, second) in [("graphemes", "text"), ("bytes", "email"), ("utf16", "url")] {
        let pages = app.pages(
            "boundary_values",
            &[
                ("max_length", most.clone()),
                ("min_length", Json::Number(300)),
                ("unit", Json::text(first)),
                ("content", Json::text(second)),
            ],
        );
        assert!(number(&pages[0], "total") > 3);
    }
    // The characters with the longest escapes and the longest names there are.
    for character in ['\u{1F468}', '\u{FBF9}', '\u{E0001}', '\u{10FFFF}'] {
        let long = character.to_string().repeat(900);
        app.pages("inspect_text", &[("text", Json::text(&long))]);
        let pages = app.pages(
            "compare_texts",
            &[("first", Json::text(&long)), ("second", Json::text("a"))],
        );
        assert!(!text(&pages[0], "verdict").is_empty());
    }
    app.pages(
        "check_pack",
        &[
            ("name", Json::text("mine")),
            ("toml", Json::text("[[values]]\nid = \"A B\"\n".repeat(400))),
        ],
    );
}

#[test]
fn a_call_the_model_got_wrong_is_answered_with_what_to_put_right() {
    let mut app = App::new();
    let one = |name, value| Json::object([(name, value)]);
    let long = "a".repeat(LONGEST_TEXT + 1);
    for (tool, arguments, says) in [
        (
            "get_values",
            Json::object([]),
            "give a field, a pack or both",
        ),
        (
            "get_values",
            one("field", Json::text("phone")),
            "postal-code",
        ),
        ("get_values", one("pack", Json::text("nope")), "whitespace"),
        (
            "get_values",
            one("kind", Json::text("email")),
            "This tool takes field, pack, page.",
        ),
        ("get_values", Json::text("email"), "must be a JSON object"),
        (
            "list_packs",
            one("page", Json::Number(1)),
            "takes no arguments",
        ),
        ("find_values", Json::object([]), "needs words"),
        ("find_values", one("words", Json::Null), "needs words"),
        (
            "find_values",
            one("words", Json::text(" ")),
            "a word to look for",
        ),
        (
            "find_values",
            one("words", Json::Number(3)),
            "words must be a string",
        ),
        (
            "inspect_text",
            one("text", Json::Text(long)),
            "longer than 200000 characters",
        ),
        ("boundary_values", Json::object([]), "max_length"),
        (
            "boundary_values",
            one("max_length", Json::text("ten")),
            "max_length",
        ),
        (
            "boundary_values",
            one("max_length", Json::Bool(true)),
            "a number or a string",
        ),
    ] {
        let said = app.call(tool, arguments).expect_err(tool);
        assert!(said.contains(says), "{tool}: {said}");
        assert!(!said.contains("--") && !said.contains("nkb "), "{said}");
    }
    // A page that is not there, and a number written as a text, which is understood.
    let page = |page| Json::object([("pack", Json::text("whitespace")), ("page", page)]);
    let said = app
        .call("get_values", page(Json::Number(9)))
        .expect_err("9");
    assert_eq!(said, "this answer has one page, so leave page out");
    assert!(app.call("get_values", page(Json::text("1"))).is_ok());
    assert!(app.call("get_values", page(Json::Number(0))).is_err());
    let half = br#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"inspect_text","arguments":{"text":"\ud83d"}}}"#;
    let said = app.say(half).expect("an answer");
    assert!(
        said.contains("half of a character: the code unit D83D"),
        "{said}"
    );
}

#[test]
fn a_text_nobody_sees_is_told_character_by_character() {
    let mut app = App::new();
    // "hi" in the tag characters, a zero width space and one the script needs.
    let sent = "a\u{E0068}\u{E0069}\u{200B}b \u{645}\u{200C}\u{627}";
    let answer = &app.pages("inspect_text", &[("text", Json::text(sent))])[0];
    let hidden = &list(answer, "hidden_messages")[0];
    assert_eq!(
        (number(hidden, "position"), text(hidden, "text")),
        (2, "hi")
    );
    let unseen: Vec<(usize, &str)> = list(answer, "characters")
        .iter()
        .filter(|one| at(one, "unseen").is_some())
        .map(|one| (number(one, "position"), text(one, "code_point")))
        .collect();
    assert_eq!(
        unseen,
        [(2, "U+E0068"), (3, "U+E0069"), (4, "U+200B"), (8, "U+200C")]
    );
    assert_eq!(
        number(answer, "total"),
        6,
        "the letters of a keyboard are left out"
    );
}

/// Every tool says it changes nothing, and the list has every tool once.
#[test]
fn every_tool_is_described_and_changes_nothing() {
    let mut app = App::new();
    let answer = app
        .say(br#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
        .expect("an answer");
    let answer = read(answer.as_bytes()).expect("JSON");
    let tools = list(at(&answer, "result").expect("a result"), "tools");
    assert_eq!(tools.len(), TOOLS.len());
    for tool in tools {
        let hints = at(tool, "annotations").expect("annotations");
        assert_eq!(at(hints, "readOnlyHint"), Some(&Value::Bool(true)));
        assert_eq!(at(hints, "openWorldHint"), Some(&Value::Bool(false)));
        let schema = at(tool, "inputSchema").expect("a schema");
        assert_eq!(
            at(schema, "additionalProperties"),
            Some(&Value::Bool(false))
        );
        assert!(text(tool, "description").len() > 60);
    }
}

/// Messages nobody would send: good ones with a few bytes changed, taken out or
/// doubled. Every answer is one line of JSON, and the server goes on.
/// The app may keep the log in a file, so a text somebody had looked at stays out of
/// it, also when the tool refuses the call. The last call shows that the log would
/// give one away: a name the tool does not know is repeated there.
#[test]
fn the_log_names_the_tool_and_never_the_text_it_looked_at() {
    const SECRET: &str = "correct horse battery staple";
    let log = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&log);
    let mut app = App::logging(Box::new(move |line| kept.borrow_mut().push(line)));

    let secret = || Json::text(SECRET);
    let too_long = || Json::Text(SECRET.repeat(LONGEST_TEXT / SECRET.len() + 1));
    let calls = [
        ("inspect_text", vec![("text", secret())]),
        ("inspect_text", vec![("text", too_long())]),
        ("inspect_text", vec![("text", secret()), ("page", secret())]),
        (
            "compare_texts",
            vec![("first", secret()), ("second", Json::text("another"))],
        ),
        ("compare_texts", vec![("first", secret())]),
        (
            "check_pack",
            vec![("name", Json::text("mine")), ("toml", secret())],
        ),
        ("find_values", vec![("words", secret())]),
    ];
    for (tool, arguments) in calls {
        let before = log.borrow().len();
        let _ = app.call(tool, Json::object(arguments));
        let lines = log.borrow()[before..].to_vec();
        assert_eq!(lines.len(), 1, "{tool}: {lines:?}");
        assert!(lines[0].starts_with(tool), "{lines:?}");
        assert!(!lines[0].contains("horse"), "{lines:?}");
    }

    let _ = app.call("get_values", Json::object([("pack", secret())]));
    assert!(log.borrow().last().expect("a line").contains(SECRET));
}

#[test]
fn no_message_stops_the_server() {
    let whole: [&[u8]; 6] = [
        br#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"get_values","arguments":{"field":"date","page":1}}}"#,
        br#"{"jsonrpc":"2.0","id":"a","method":"tools/call","params":{"name":"boundary_values","arguments":{"min_number":-1.5,"max_number":"9","step":0.5}}}"#,
        br#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"inspect_text","arguments":{"text":"\ud83d\udc4d\u200b"}}}"#,
        br#"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"check_pack","arguments":{"name":"a","toml":"format = 1\n[pack]\nid = 'a'"}}}"#,
        br#"{"jsonrpc":"2.0","id":3,"method":"server/discover","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}"#,
        br#"{"jsonrpc":"2.0","id":4,"method":"prompts/get","params":{"name":"why_not_equal","arguments":{"first":"a","second":"b"}}}"#,
    ];
    let mut app = App::new();
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state % below as u64).expect("small")
    };
    let mut results = 0;
    for _ in 0..20_000 {
        let mut bytes = whole[next(whole.len())].to_vec();
        for _ in 0..=next(3) {
            let place = next(bytes.len());
            match next(3) {
                0 => bytes[place] = u8::try_from(next(256)).expect("a byte"),
                1 => drop(bytes.remove(place)),
                _ => bytes.insert(place, bytes[place]),
            }
        }
        // Damage can hit the id or the method, so some lines get no answer.
        let Some(answer) = app.say(&bytes) else {
            continue;
        };
        assert!(answer.is_ascii() && !answer.contains('\n'), "{answer}");
        let answer = read(answer.as_bytes()).expect("JSON");
        assert!(at(&answer, "result").is_some() != at(&answer, "error").is_some());
        assert!(
            !format!("{answer:?}").contains("a fault in it"),
            "{}",
            String::from_utf8_lossy(&bytes)
        );
        results += usize::from(at(&answer, "result").is_some());
    }
    assert!((1_000..19_000).contains(&results), "{results}");
    let alive = app
        .say(br#"{"jsonrpc":"2.0","id":5,"method":"ping"}"#)
        .expect("an answer");
    assert_eq!(alive, r#"{"jsonrpc":"2.0","id":5,"result":{}}"#);
}
