//! The conversations a person can start by name from their app's own menu, with a few
//! blanks to fill in. Each one says which tools to use and what to come back with, so
//! the person does not have to know the tools.

use super::arguments::half_a_character;
use super::message::{Code, Named, REPEATED, Refusal};
use super::written::written;
use crate::json::Json;
use crate::json::read::{Members, Value, member};
use nkb_core::text::shown_prose;

/// The longest text a blank takes, in characters.
const LONGEST_BLANK: usize = 1000;

struct Prompt {
    name: &'static str,
    title: &'static str,
    about: &'static str,
    blanks: &'static [Blank],
    /// The text of the message, with each blank as its name in braces and at most one
    /// on a line. A line whose blank was left empty is left out.
    text: &'static str,
}

struct Blank {
    name: &'static str,
    about: &'static str,
    needed: bool,
    /// Whether every character counts, white space at an end included. Such a text
    /// goes into the message as a JSON string, where the ones nobody sees are escapes.
    exact: bool,
}

const FIELD: Blank = Blank {
    name: "field",
    about: "The field to test, such as: the e-mail field of the sign-up form",
    needed: true,
    exact: false,
};

const RULE: Blank = Blank {
    name: "rule",
    about: "What the field takes, such as: up to 255 characters",
    needed: false,
    exact: false,
};

static PROMPTS: [Prompt; 3] = [
    Prompt {
        name: "test_a_field",
        title: "Plan tests of a field",
        about: "Suggest what to type into a field to break it, and what should happen instead.",
        blanks: &[FIELD, RULE],
        text: "\
Plan the tests of one field with the tools of Naughty Keyboard.
The field: {field}
What it takes: {rule}

1. Pick the kind of field that fits and call get_values for it.
2. If the field has a limit of length, a range of numbers or a range of dates, call boundary_values with it.
3. Show me a table of at most 20 values, the most likely to break this field first: the value, what it may break, what a correct application does.
4. Say which kinds of problem you left out. Do not write test code before I choose.",
    },
    Prompt {
        name: "write_field_tests",
        title: "Write data-driven tests of a field",
        about: "Write one test that runs over a table of values from the catalogue.",
        blanks: &[
            FIELD,
            RULE,
            Blank {
                name: "framework",
                about: "The test framework, such as: Playwright in TypeScript. The one of the project when left out",
                needed: false,
                exact: false,
            },
        ],
        text: "\
Write data-driven tests of one field with the values of Naughty Keyboard.
The field: {field}
What it takes: {rule}
The test framework: {framework}

1. Look at how this project writes its tests and follow it.
2. Call get_values for the kind of field, and boundary_values for a limit it has.
3. Keep the values in one table with their names, and write one test that runs over it.
4. Assert what each value says a correct application does. Not only that nothing crashed.
5. Write a character nobody sees as an escape in the code, never as itself.
6. Make long values in the code from their parts instead of pasting them.",
    },
    Prompt {
        name: "why_not_equal",
        title: "Find why two texts are not equal",
        about: "Explain why a comparison of two texts that look the same fails.",
        blanks: &[
            Blank {
                name: "first",
                about: "One of the texts",
                needed: true,
                exact: true,
            },
            Blank {
                name: "second",
                about: "The other text",
                needed: true,
                exact: true,
            },
        ],
        text: "\
These two texts look the same and are not equal. Find out why with compare_texts of Naughty Keyboard.
The first, as a JSON string: {first}
The second, as a JSON string: {second}

Send both as they stand here, with every escape and without the quotes around them, and set escaped to true. Then tell me which character differs, where such a character usually comes from, and how the code should treat it.",
    },
];

/// The answer to `prompts/list`.
pub(super) fn listed() -> Json {
    let prompts = PROMPTS.iter().map(|prompt| {
        let blanks = prompt.blanks.iter().map(|blank| {
            Json::object([
                ("name", Json::text(blank.name)),
                ("description", Json::text(blank.about)),
                ("required", Json::Bool(blank.needed)),
            ])
        });
        Json::object([
            ("name", Json::text(prompt.name)),
            ("title", Json::text(prompt.title)),
            ("description", Json::text(prompt.about)),
            ("arguments", Json::Array(blanks.collect())),
        ])
    });
    Json::Array(prompts.collect())
}

/// The answer to `prompts/get`: the message with its blanks filled in.
pub(super) fn said(params: &Members) -> Result<Named, Refusal> {
    let wrong = |sentence: String| Refusal::new(Code::InvalidParams, sentence);
    let name = member(params, "name")
        .and_then(Value::as_text)
        .unwrap_or_default();
    let prompt = PROMPTS
        .iter()
        .find(|prompt| prompt.name == name)
        .ok_or_else(|| {
            wrong(format!(
                "there is no prompt \"{}\": prompts/list names every prompt",
                shown_prose(name, REPEATED)
            ))
        })?;
    let none = Members::new();
    let given = match member(params, "arguments") {
        None | Some(Value::Null) => &none,
        Some(Value::Object(given)) => given,
        Some(_) => {
            return Err(wrong(
                "the arguments of a prompt must be an object of strings".to_owned(),
            ));
        }
    };
    let mut filled = Vec::new();
    for blank in prompt.blanks {
        let text = match member(given, blank.name) {
            None | Some(Value::Null) => "",
            Some(Value::Text(text)) if blank.exact => text,
            Some(Value::Text(text)) => text.trim(),
            Some(Value::HalfPair(unit)) => {
                return Err(wrong(half_a_character(blank.name, *unit)));
            }
            Some(_) => return Err(wrong(format!("{} must be a string", blank.name))),
        };
        if text.is_empty() && blank.needed {
            return Err(wrong(format!("this prompt needs {}", blank.name)));
        }
        if text.chars().count() > LONGEST_BLANK {
            return Err(wrong(format!(
                "{} takes up to {LONGEST_BLANK} characters",
                blank.name
            )));
        }
        let text = if blank.exact {
            written(&Json::text(text))
        } else {
            text.to_owned()
        };
        filled.push((format!("{{{}}}", blank.name), text));
    }
    let lines = prompt.text.lines().filter_map(|line| {
        match filled.iter().find(|(blank, _)| line.contains(&**blank)) {
            None => Some(line.to_owned()),
            Some((_, text)) if text.is_empty() => None,
            Some((blank, text)) => Some(line.replace(&**blank, text)),
        }
    });
    let text = lines.collect::<Vec<_>>().join("\n");
    Ok(vec![
        ("description", Json::text(prompt.about)),
        (
            "messages",
            Json::Array(vec![Json::object([
                ("role", Json::text("user")),
                (
                    "content",
                    Json::object([("type", Json::text("text")), ("text", Json::Text(text))]),
                ),
            ])]),
        ),
    ])
}
