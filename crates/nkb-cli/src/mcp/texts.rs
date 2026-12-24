//! The tools that count on what the assistant sent: the values for the limit of a
//! field, what a text is made of, where two texts differ, and whether a pack follows
//! the rules.

use super::arguments::Arguments;
use super::catalogue::{Catalogue, text_members};
use super::page::{CHARACTERS, VALUES, page};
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
use nkb_core::hidden::{Fate, Needed, hidden, messages};
use nkb_core::inspect::{Described, Item, Row, rows, summary};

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

/// `inspect_text`.
pub(super) fn inspect_text(_: &Catalogue, arguments: &Arguments<'_>) -> Result<Json, String> {
    let items = items_of(arguments.needed_text("text")?);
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
    let mut members = vec![
        ("unicode", Json::Text(unicode_version())),
        ("length", sizes(&items)),
        ("shape", Json::Text(shape_line(&counted.shape))),
        ("changed_by_normalization", Json::Array(changed.collect())),
        (
            "hidden_messages",
            Json::Array(
                messages(&hidden)
                    .into_iter()
                    .map(|message| {
                        Json::object([
                            ("position", Json::count(message.at + 1)),
                            ("text", Json::Text(message.text)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ];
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
    let first = items_of(arguments.needed_text("first")?);
    let second = items_of(arguments.needed_text("second")?);
    let compared = compare(&first, &second);
    let mut members = vec![
        ("verdict", Json::text(verdict_name(compared.verdict))),
        ("meaning", Json::text(verdict_sentence(compared.verdict))),
        ("first", sizes(&first)),
        ("second", sizes(&second)),
        ("same_start", Json::count(compared.same_start)),
    ];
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

/// `check_pack`.
pub(super) fn check_pack(_: &Catalogue, arguments: &Arguments<'_>) -> Result<Json, String> {
    let name = arguments.needed_text("name")?;
    let text = arguments.needed_text("toml")?;
    let name = name.strip_suffix(".toml").unwrap_or(name);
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
    let file = format!("{name}.toml");
    members.push((
        "problems",
        Json::Array(
            shown
                .iter()
                .map(|problem| lint_json::problem(problem, &file))
                .collect(),
        ),
    ));
    members.push((
        "not_checked",
        Json::Array(report.skipped.iter().map(lint_json::skipped_rule).collect()),
    ));
    Ok(Json::object(members))
}
