//! The arguments of a tool: what the model is told about them, and how the ones it
//! sent are read. One list says both, so a tool cannot take an argument it does not
//! describe.
//!
//! Every refusal here is a sentence for the model, which it answers with a better call.
//! So it names the argument, says what it has to be, and never says less than that.

use super::catalogue::Catalogue;
use crate::json::Json;
use crate::json::read::{Members, Value, member};

/// The longest text a tool takes, in characters. Looking at one of this length takes
/// under a quarter of a second.
pub(super) const LONGEST_TEXT: usize = 200_000;

/// What an argument may hold.
#[derive(Clone, Copy)]
pub(super) enum Kind {
    Text,
    /// A whole number from 1, and up to this one where there is a most.
    Whole(Option<u32>),
    Number,
    /// One of a few words, which the catalogue may decide.
    OneOf(fn(&Catalogue) -> Vec<String>),
}

pub(super) struct Argument {
    pub(super) name: &'static str,
    pub(super) about: &'static str,
    pub(super) kind: Kind,
    pub(super) needed: bool,
}

impl Argument {
    pub(super) const fn new(name: &'static str, kind: Kind, about: &'static str) -> Self {
        Self {
            name,
            about,
            kind,
            needed: false,
        }
    }

    pub(super) const fn needed(name: &'static str, kind: Kind, about: &'static str) -> Self {
        Self {
            name,
            about,
            kind,
            needed: true,
        }
    }

    fn schema(&self, catalogue: &Catalogue) -> Json {
        let mut members = Vec::new();
        match self.kind {
            Kind::Text => members.push(("type", Json::text("string"))),
            Kind::Number => members.push(("type", Json::text("number"))),
            Kind::Whole(most) => {
                members.push(("type", Json::text("integer")));
                members.push(("minimum", Json::Number(1)));
                members.extend(most.map(|most| ("maximum", Json::Number(i64::from(most)))));
            }
            Kind::OneOf(words) => {
                members.push(("type", Json::text("string")));
                let words = words(catalogue).into_iter().map(Json::Text).collect();
                members.push(("enum", Json::Array(words)));
            }
        }
        members.push(("description", Json::text(self.about)));
        Json::object(members)
    }
}

/// The arguments of one tool as JSON Schema, which is how the protocol describes them.
pub(super) fn schema(takes: &[Argument], catalogue: &Catalogue) -> Json {
    let needed: Vec<Json> = takes
        .iter()
        .filter(|one| one.needed)
        .map(|one| Json::text(one.name))
        .collect();
    let mut members = vec![
        ("type", Json::text("object")),
        (
            "properties",
            Json::object(takes.iter().map(|one| (one.name, one.schema(catalogue)))),
        ),
    ];
    if !needed.is_empty() {
        members.push(("required", Json::Array(needed)));
    }
    members.push(("additionalProperties", Json::Bool(false)));
    Json::object(members)
}

/// The arguments of one call. A null is the same as none.
pub(super) struct Arguments<'a> {
    takes: &'a [Argument],
    given: &'a Members,
}

static NOTHING: Members = Members::new();

/// `255.0` as `255`. JSON Schema takes both for a whole number, and an app that keeps
/// every number as a fraction sends the first.
fn without_zeros(number: &str) -> &str {
    match number.split_once('.') {
        Some((whole, fraction)) if fraction.bytes().all(|digit| digit == b'0') => whole,
        _ => number,
    }
}

/// What is said about a text that ends or breaks in the middle of a character.
pub(super) fn half_a_character(name: &str, unit: u16) -> String {
    format!(
        "{name} holds half of a character: the code unit {unit:04X} without its other half. Send the character whole."
    )
}

impl<'a> Arguments<'a> {
    /// The arguments given, once each of them is one the tool takes and every one it
    /// needs is there.
    pub(super) fn of(takes: &'a [Argument], given: Option<&'a Value>) -> Result<Self, String> {
        let given = match given {
            None | Some(Value::Null) => &NOTHING,
            Some(Value::Object(members)) => members,
            Some(_) => return Err("the arguments must be a JSON object".to_owned()),
        };
        let names = || takes.iter().map(|one| one.name).collect::<Vec<_>>();
        if let Some((name, _)) = given.iter().find(|(name, _)| !names().contains(&&**name)) {
            return Err(if takes.is_empty() {
                "this tool takes no arguments".to_owned()
            } else {
                format!(
                    "there is no argument \"{name}\". This tool takes {}.",
                    names().join(", ")
                )
            });
        }
        let arguments = Self { takes, given };
        match takes
            .iter()
            .find(|one| one.needed && arguments.value(one.name).is_none())
        {
            Some(missing) => Err(format!("this tool needs {}", missing.name)),
            None => Ok(arguments),
        }
    }

    fn value(&self, name: &str) -> Option<&'a Value> {
        member(self.given, name).filter(|value| **value != Value::Null)
    }

    /// The text of an argument, when it was given.
    pub(super) fn text(&self, name: &str) -> Result<Option<&'a str>, String> {
        match self.value(name) {
            None => Ok(None),
            Some(Value::Text(text)) if text.chars().count() > LONGEST_TEXT => Err(format!(
                "{name} is longer than {LONGEST_TEXT} characters, the most this tool looks at"
            )),
            Some(Value::Text(text)) => Ok(Some(text)),
            Some(Value::HalfPair(unit)) => Err(half_a_character(name, *unit)),
            Some(_) => Err(format!("{name} must be a string")),
        }
    }

    /// The text of an argument the tool needs.
    pub(super) fn needed_text(&self, name: &str) -> Result<&'a str, String> {
        self.text(name)?
            .ok_or_else(|| format!("this tool needs {name}"))
    }

    /// A number or a text as it was written, for a reader of its own.
    pub(super) fn word(&self, name: &str) -> Result<Option<&'a str>, String> {
        let is_whole = |one: &Argument| one.name == name && matches!(one.kind, Kind::Whole(_));
        match self.value(name) {
            Some(Value::Number(number)) if self.takes.iter().any(is_whole) => {
                Ok(Some(without_zeros(number)))
            }
            Some(Value::Number(number)) => Ok(Some(number)),
            _ => self
                .text(name)
                .map_err(|_| format!("{name} must be a number or a string")),
        }
    }

    /// A whole number from 1. A model that writes it as a string is understood.
    pub(super) fn whole(&self, name: &str) -> Result<Option<usize>, String> {
        let Some(word) = self.word(name)? else {
            return Ok(None);
        };
        word.parse()
            .ok()
            .filter(|&number: &usize| number > 0)
            .map(Some)
            .ok_or_else(|| format!("{name} must be a whole number from 1"))
    }
}
