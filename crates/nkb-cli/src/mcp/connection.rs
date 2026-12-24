//! One app at the other end: what it said so far, and the answer to its next line.
//!
//! # Two kinds of no
//!
//! An error of the protocol tells the app it sent something wrong, and the model
//! never reads it. A tool called with an argument it cannot use answers instead, with
//! a sentence marked as an error, because the model reads that and can put its next
//! call right.
//!
//! # Why an answer is text and nothing else
//!
//! The specification has a second place for the same answer as an object. An app may
//! hand the model both, which doubles what each call costs, and an object reaches the
//! model with the characters nobody sees as themselves.

use super::arguments::Arguments;
use super::catalogue::Catalogue;
use super::limits::Budget;
use super::lines::{LONGEST_LINE, Line};
use super::message::{
    Code, Id, Message, Named, REPEATED, Refusal, Unread, answered, client, complete, decode,
    legacy_version, modern_version, server_info, speaks_for_itself, supported,
};
use super::{prompts, tools};
use crate::json::Json;
use crate::json::read::{Members, Value, member};
use nkb_core::character::{Category, category};
use nkb_core::normalization::may_change;
use nkb_core::text::{needs_escaping, shown_prose};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

/// What the app is told this server is for. The model reads it before anything else.
const INSTRUCTIONS: &str = "\
Naughty Keyboard is a catalogue of text values that break software. Each value comes with what it \
breaks and what a correct application does with it, so a test can assert more than that nothing \
crashed. Use it when you plan or write tests of a form, an input field, an API, an import or a \
search. Ask get_values for the kind of field you are testing, boundary_values when the field states \
a limit, and find_values when you look for one problem by name. A character that a person cannot \
see, or that copying may change, stands in these answers as a JSON escape such as \\u200b. Keep \
it as an escape in the code you write, never as the character itself. Values with \"risk\": \
\"offensive\" look like attacks: use them only on systems the person owns or is allowed to test.";

/// How much of a refusal is sent. Some repeat a word of the call, which can be long.
const LONGEST_REFUSAL: usize = 1000;

pub(super) struct Connection<L: FnMut(String)> {
    catalogue: Catalogue,
    say: L,
    budget: Budget,
    /// Whether the app was already told it asks too often.
    slowed: bool,
    /// The version an `initialize` agreed on.
    legacy: Option<&'static str>,
    client: String,
}

impl<L: FnMut(String)> Connection<L> {
    /// A connection nothing was said on. `say` takes a line for the log.
    pub(super) const fn new(catalogue: Catalogue, say: L) -> Self {
        Self {
            catalogue,
            say,
            budget: Budget::new(),
            slowed: false,
            legacy: None,
            client: String::new(),
        }
    }

    /// The answer to one line, or `None` where nobody waits for one.
    pub(super) fn answer(&mut self, line: &Line, now: Instant) -> Option<String> {
        let unread = match line {
            Line::Whole(bytes) if bytes.trim_ascii().is_empty() => return None,
            Line::Whole(bytes) => match decode(bytes) {
                Ok(message) => return self.reply(&message, now),
                Err(unread) => unread,
            },
            Line::TooLong => Unread {
                id: None,
                refusal: Refusal::new(
                    Code::InvalidRequest,
                    format!("a message longer than {LONGEST_LINE} bytes is not read"),
                ),
            },
        };
        self.may_ask(now).then(|| {
            (self.say)(format!("refused a message: {}", unread.refusal.message));
            unread.refusal.sent(unread.id.as_ref(), self.legacy)
        })
    }

    fn reply(&mut self, message: &Message, now: Instant) -> Option<String> {
        let id = message.id.as_ref()?;
        if !self.may_ask(now) {
            let busy = Refusal::new(Code::Busy, "too many requests: wait a moment and try again");
            return Some(busy.sent(Some(id), None));
        }
        Some(self.serve(id, message))
    }

    /// Whether one more request is answered. The log says once that they are not.
    fn may_ask(&mut self, now: Instant) -> bool {
        let may = self.budget.spend(now);
        if !may && !self.slowed {
            (self.say)("too many requests: refusing until the app slows down".to_owned());
        }
        self.slowed = !may;
        may
    }

    fn serve(&mut self, id: &Id, message: &Message) -> String {
        match self.result(message) {
            Ok(result) => answered(id, result),
            Err(refusal) => {
                (self.say)(format!(
                    "{}: refused, {}",
                    shown_prose(&message.method, REPEATED),
                    refusal.message
                ));
                refusal.sent(Some(id), None)
            }
        }
    }

    fn result(&mut self, message: &Message) -> Result<Named, Refusal> {
        let params = &message.params;
        let alone = speaks_for_itself(params);
        if message.method == "ping" && !alone {
            // Before the version is settled: the legacy rules allow it before
            // initialize.
            return Ok(Vec::new());
        }
        let version = match (message.method.as_str(), self.legacy) {
            ("initialize", _) => legacy_version(params)?,
            (_, Some(agreed)) if !alone => agreed,
            _ => modern_version(params)?,
        };
        self.meet(params);
        let (result, keeps) = match message.method.as_str() {
            "ping" => (Vec::new(), false),
            "initialize" => {
                self.legacy = Some(version);
                let result = vec![
                    ("protocolVersion", Json::text(version)),
                    ("capabilities", capabilities()),
                    ("serverInfo", server_info()),
                    ("instructions", Json::text(INSTRUCTIONS)),
                ];
                (result, false)
            }
            "server/discover" => {
                let result = vec![
                    ("supportedVersions", supported()),
                    ("capabilities", capabilities()),
                    ("instructions", Json::text(INSTRUCTIONS)),
                ];
                (result, true)
            }
            "tools/list" => {
                whole_list(params)?;
                (vec![("tools", tools::listed(&self.catalogue))], true)
            }
            "prompts/list" => {
                whole_list(params)?;
                (vec![("prompts", prompts::listed())], true)
            }
            "prompts/get" => (prompts::said(params)?, false),
            "tools/call" => (self.call(params)?, false),
            other => {
                return Err(Refusal::new(
                    Code::UnknownMethod,
                    format!(
                        "this server has no method \"{}\"",
                        shown_prose(other, REPEATED)
                    ),
                ));
            }
        };
        Ok(complete(result, version, keeps))
    }

    /// Writes the name of the app into the log, once for each name.
    fn meet(&mut self, params: &Members) {
        if let Some(name) = client(params).filter(|name| *name != self.client) {
            (self.say)(format!("app: {name}"));
            self.client = name;
        }
    }

    fn call(&mut self, params: &Members) -> Result<Named, Refusal> {
        let name = member(params, "name")
            .and_then(Value::as_text)
            .unwrap_or_default();
        let Some(tool) = tools::named(name) else {
            return Err(Refusal::new(
                Code::InvalidParams,
                format!(
                    "there is no tool \"{}\": tools/list names every tool",
                    shown_prose(name, REPEATED)
                ),
            ));
        };
        let given = member(params, "arguments");
        let catalogue = &self.catalogue;
        // A fault in one tool ends the call and not the server. The catalogue does not
        // change, so nothing is left half done.
        let answer = catch_unwind(AssertUnwindSafe(|| {
            let arguments = Arguments::of(tool.arguments, given)?;
            (tool.run)(catalogue, &arguments)
        }));
        match answer {
            Err(_) => Err(Refusal::new(
                Code::Internal,
                format!("the tool {name} failed inside this program, which is a fault in it"),
            )),
            Ok(Ok(answer)) => {
                (self.say)(format!("{name}: answered"));
                Ok(vec![(
                    "content",
                    content(answer.on_one_line(is_lost_in_a_copy)),
                )])
            }
            Ok(Err(sentence)) => {
                (self.say)(format!(
                    "{name}: refused, {}",
                    shown_prose(&sentence, LONGEST_REFUSAL)
                ));
                Ok(vec![
                    ("content", content(shown_prose(&sentence, LONGEST_REFUSAL))),
                    ("isError", Json::Bool(true)),
                ])
            }
        }
    }
}

fn content(text: String) -> Json {
    Json::Array(vec![Json::object([
        ("type", Json::text("text")),
        ("text", Json::Text(text)),
    ])])
}

/// This server sends a list whole, so it has no place to go on from.
fn whole_list(params: &Members) -> Result<(), Refusal> {
    match member(params, "cursor") {
        None | Some(Value::Null) => Ok(()),
        Some(_) => Err(Refusal::new(
            Code::InvalidParams,
            "this server sends the whole list in one answer, so there is no cursor to continue from",
        )),
    }
}

fn capabilities() -> Json {
    let fixed = || Json::object([("listChanged", Json::Bool(false))]);
    Json::object([("tools", fixed()), ("prompts", fixed())])
}

/// Whether a model would lose or change this character on the way from an answer into
/// the code it writes: one nobody sees, one with no meaning of its own yet, and one
/// that a normalized copy replaces or joins to its neighbour - an accent that stands
/// alone, a Kelvin sign that becomes a K. The escape survives where the character
/// does not.
fn is_lost_in_a_copy(character: char) -> bool {
    !character.is_ascii()
        && (needs_escaping(character, false)
            || may_change(character.encode_utf8(&mut [0; 4]))
            || matches!(
                category(character),
                Category::Co | Category::Cn | Category::Cs
            ))
        || character == '\u{7F}'
}
