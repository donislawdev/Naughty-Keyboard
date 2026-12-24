//! The tools that count on what the assistant sent: the values for the limit of a
//! field, what a text is made of, where two texts differ, and whether a pack follows
//! the rules.

use super::arguments::{Arguments, Looked};
use super::catalogue::{Catalogue, text_members};
use super::message::Named;
use super::page::{CHARACTERS, VALUES, page};
use super::written::{fits, start_of};
use crate::boundary::output::{about, rule_member};
use crate::json::Json;
use crate::lint_json;
use crate::rule_args::{Refusal, RuleOption, RuleWishes, see_help};
use crate::tool::compare::output::verdict_name;
use nkb_adapters::boundary_text::value_name;
use nkb_adapters::character_cells::{cells, unicode_version};
use nkb_adapters::i18n::{shape_line, verdict_sentence};
use nkb_adapters::{BuiltInCatalogue, TomlPackFormat};
use nkb_app::{LintOutcome, PackSource, SourceError, lint_pack};
use nkb_core::boundary;
use nkb_core::compare::compare;
use nkb_core::hidden::{Fate, Message, Needed, hidden, messages};
use nkb_core::inspect::{Described, Item, Row, rows, summary};
use nkb_core::lint::{LintProblem, SkippedRule};

/// How many hidden messages are told, and how many of their characters in all. The
/// longest text there is can hold fifty thousand of them.
const MESSAGES: usize = 10;
const OF_MESSAGES: usize = 500;

/// The longest name of a pack that is checked, in characters: what a file system takes,
/// with room for the ending.
const LONGEST_NAME: usize = 250;

/// How many characters of a key, an id or a name are repeated, from the first of these
/// that keeps the answer short enough. With the last one it always is.
const QUOTED: [usize; 4] = [800, 200, 50, 10];

/// The command whose options the rule of a field is given with.
const BOUNDARY: &str = "boundary";

/// The name a rule option has as an argument: `max_length` for `--max-length`.
pub(super) fn argument_of(option: RuleOption) -> String {
    option.option().trim_start_matches('-').replace('-', "_")
}

/// `boundary_values`.
pub(super) fn boundary_values(_: &Catalogue, arguments: &Arguments<'_>) -> Result<Json, String> {
    let mut wishes = RuleWishes::default();
    let mut command = format!("nkb {BOUNDARY}");
    for option in RuleOption::ALL {
        if let Some(word) = arguments.word(&argument_of(option))? {
            wishes
                .take(option, Some(word), BOUNDARY)
                .map_err(|refusal| in_arguments(&refusal))?;
            command = format!("{command} {} {word}", option.option());
        }
    }
    let rule = wishes
        .settled(BOUNDARY)
        .map_err(|refusal| in_arguments(&refusal))?;
    let made = boundary::values(rule);
    let page = page(arguments, made.len(), VALUES)?;
    let shown = made.get(page.items).unwrap_or_default();
    let mut members = vec![rule_member(rule)];
    members.extend(page.members);
    let values = shown.iter().map(|value| {
        let mut members = vec![
            ("id", Json::Text(value.id())),
            ("name", Json::Text(value_name(value))),
        ];
        let text = text_members(&value.body(), || command.clone());
        members.extend(text.into_iter().filter(|(name, _)| *name != "characters"));
        members.extend(about(value));
        Json::object(members)
    });
    members.push(("values", Json::Array(values.collect())));
    Ok(Json::object(members))
}

/// A refusal of the command line in the words of the arguments, without the line that
/// says which help to read.
fn in_arguments(refusal: &Refusal) -> String {
    let help = see_help(BOUNDARY);
    let sentence = refusal
        .iter()
        .filter(|line| **line != help)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    RuleOption::ALL
        .into_iter()
        .fold(sentence, |sentence, option| {
            sentence.replace(option.option(), &argument_of(option))
        })
}

/// What the model has to hear about how its text was read, beside the answer.
fn doubt<const N: usize>(looked: &Looked<'_, N>, nothing: bool) -> Option<(&'static str, Json)> {
    let said = looked.doubt(nothing)?;
    Some(("before_you_trust_this", Json::Text(said)))
}

fn items_of(text: &str) -> Vec<Item> {
    text.chars().map(Item::Scalar).collect()
}

/// How long a text is in each unit a limit may be counted in.
fn sizes(items: &[Item]) -> Json {
    let counted = summary(items);
    Json::object([
        ("graphemes", Json::count(counted.graphemes)),
        ("code_points", Json::count(counted.code_points)),
        ("utf16_units", Json::count(counted.utf16_units)),
        ("bytes", Json::count(counted.bytes)),
    ])
}

/// One character: where it stands, itself, and what the standard calls it.
fn character(row: &Row) -> Vec<(&'static str, Json)> {
    let said = cells(&row.what);
    let mut members = vec![("position", Json::count(row.position))];
    if let Described::Character { character, .. } = &row.what {
        members.push(("character", Json::text(character.to_string())));
    }
    members.extend(said.code_point.map(|code| ("code_point", Json::Text(code))));
    members.push(("name", Json::Text(said.name)));
    members
}

/// What a person would not know about a character they cannot see.
const fn unseen(fate: Fate) -> &'static str {
    match fate {
        Fate::Removed => "not seen, and nothing in the text needs it",
        Fate::Space => "looks like a space and is another character",
        Fate::LineBreak => "looks like a line break and is another character",
        Fate::Kept(Needed::Emoji) => "not seen, and the emoji here needs it",
        Fate::Kept(Needed::Script) => "not seen, and this script needs it",
    }
}

/// The messages hidden in a text, and a note when they are not all told whole.
fn hidden_messages(messages: &[Message]) -> Named {
    let mut room = OF_MESSAGES;
    let mut whole = messages.len() <= MESSAGES;
    let mut told = Vec::new();
    for message in messages.iter().take(MESSAGES) {
        let length = message.text.chars().count();
        let mut members = vec![
            ("position", Json::count(message.at + 1)),
            ("text", Json::Text(start_of(&message.text, room))),
        ];
        if length > room {
            members.push(("characters", Json::count(length)));
            whole = false;
        }
        room = room.saturating_sub(length);
        told.push(Json::object(members));
    }
    let mut members = vec![("hidden_messages", Json::Array(told))];
    if !whole {
        members.push((
            "hidden_messages_note",
            Json::Text(format!(
                "Not all of them are here in full. This text holds {} hidden messages. One that is cut says in characters how long it is.",
                messages.len()
            )),
        ));
    }
    members
}

/// `inspect_text`.
pub(super) fn inspect_text(_: &Catalogue, arguments: &Arguments<'_>) -> Result<Json, String> {
    let looked = arguments.looked_at(["text"])?;
    let [text] = &looked.texts;
    let items = items_of(text);
    let counted = summary(&items);
    let hidden = hidden(&items);
    // The letters, digits and marks of a keyboard say nothing a model does not see.
    let told: Vec<Row> = rows(&items)
        .filter(|row| match &row.what {
            Described::Character { character, .. } => !matches!(character, ' '..='~' | '\n'),
            Described::BadByte(_) | Described::LoneSurrogate(_) => true,
        })
        .collect();
    let page = page(arguments, told.len(), CHARACTERS)?;
    let shown = told.get(page.items).unwrap_or_default();
    let changed = counted
        .normalization
        .iter()
        .filter(|form| form.changes)
        .map(|form| Json::text(form.form.name()));
    let mut members = Named::new();
    members.extend(doubt(&looked, told.is_empty()));
    members.extend([
        ("unicode", Json::Text(unicode_version())),
        ("length", sizes(&items)),
        ("shape", Json::Text(shape_line(&counted.shape))),
        ("changed_by_normalization", Json::Array(changed.collect())),
    ]);
    members.extend(hidden_messages(&messages(&hidden)));
    members.extend(page.members);
    let characters = shown.iter().map(|row| {
        let mut members = character(row);
        let at = hidden.binary_search_by_key(&row.position, |one| one.at + 1);
        if let Some(one) = at.ok().and_then(|at| hidden.get(at)) {
            members.push(("unseen", Json::text(unseen(one.fate))));
        }
        Json::object(members)
    });
    members.push(("characters", Json::Array(characters.collect())));
    Ok(Json::object(members))
}

/// `compare_texts`.
pub(super) fn compare_texts(_: &Catalogue, arguments: &Arguments<'_>) -> Result<Json, String> {
    let looked = arguments.looked_at(["first", "second"])?;
    let [first, second] = &looked.texts;
    let (first, second) = (items_of(first), items_of(second));
    let compared = compare(&first, &second);
    let mut members = vec![
        ("verdict", Json::text(verdict_name(compared.verdict))),
        ("meaning", Json::text(verdict_sentence(compared.verdict))),
    ];
    members.extend(doubt(&looked, first == second));
    members.extend([
        ("first", sizes(&first)),
        ("second", sizes(&second)),
        ("same_start", Json::count(compared.same_start)),
    ]);
    let Some(changes) = &compared.changes else {
        members.push((
            "note",
            Json::text("They differ in too many places to list each one."),
        ));
        return Ok(Json::object(members));
    };
    let told: Vec<(usize, &str, &Row)> = changes
        .iter()
        .enumerate()
        .flat_map(|(place, change)| {
            [("first", &change.first), ("second", &change.second)]
                .into_iter()
                .flat_map(move |(of, rows)| rows.iter().map(move |row| (place + 1, of, row)))
        })
        .collect();
    let page = page(arguments, told.len(), CHARACTERS)?;
    let shown = told.get(page.items).unwrap_or_default();
    members.extend(page.members);
    let differences = shown.iter().map(|(place, of, row)| {
        let mut members = vec![("place", Json::count(*place)), ("only_in", Json::text(*of))];
        members.extend(character(row));
        Json::object(members)
    });
    members.push(("differences", Json::Array(differences.collect())));
    Ok(Json::object(members))
}

/// The one pack the assistant sent, and the packs built in for a translation to name.
struct Sent<'a> {
    name: &'a str,
    text: &'a str,
}

impl PackSource for Sent<'_> {
    fn read(&self, id: &str) -> Result<String, SourceError> {
        if id == self.name {
            Ok(self.text.to_owned())
        } else {
            BuiltInCatalogue::new().read(id)
        }
    }
}

/// What was found in a pack, with the words it repeats from there cut to `most`
/// characters each.
fn findings(problems: &[LintProblem], skipped: &[SkippedRule], file: &str, most: usize) -> Named {
    let cut = |text: &Option<String>| text.as_deref().map(|text| start_of(text, most));
    let file = start_of(file, most);
    let problems = problems.iter().map(|problem| {
        let problem = LintProblem {
            subject: cut(&problem.subject),
            owner: cut(&problem.owner),
            ..problem.clone()
        };
        lint_json::problem(&problem, &file)
    });
    let not_checked = skipped.iter().map(|rule| {
        let rule = SkippedRule {
            subject: cut(&rule.subject),
            ..rule.clone()
        };
        lint_json::skipped_rule(&rule)
    });
    vec![
        ("problems", Json::Array(problems.collect())),
        ("not_checked", Json::Array(not_checked.collect())),
    ]
}

/// `check_pack`.
pub(super) fn check_pack(_: &Catalogue, arguments: &Arguments<'_>) -> Result<Json, String> {
    let name = arguments.needed_text("name")?;
    let text = arguments.needed_text("toml")?;
    let name = name.strip_suffix(".toml").unwrap_or(name);
    if name.chars().count() > LONGEST_NAME {
        return Err(format!(
            "name is longer than {LONGEST_NAME} characters. It has to be the id of the pack, which is also the name of its file."
        ));
    }
    let LintOutcome::Judged(report) = lint_pack(&Sent { name, text }, &TomlPackFormat, name) else {
        return Err("this pack could not be read".to_owned());
    };
    let page = page(arguments, report.problems.len(), VALUES)?;
    let shown = report.problems.get(page.items).unwrap_or_default();
    let mut members = vec![
        ("accepted", Json::Bool(report.accepted())),
        ("errors", Json::count(report.errors())),
        ("warnings", Json::count(report.warnings())),
    ];
    members.extend(page.members);

    // A problem quotes the pack, and a key or an id may be as long as the whole file.
    // So it is quoted in full when there is room, and by its first words when not.
    let file = format!("{name}.toml");
    let mut answer = Json::Null;
    for most in QUOTED {
        let found = findings(shown, &report.skipped, &file, most);
        answer = Json::object(members.iter().cloned().chain(found));
        if fits(&answer) {
            break;
        }
    }
    Ok(answer)
}
