//! The tools, as the assistant is told about them. The names and the arguments are a
//! public contract: they stand in prompts people keep.
//!
//! Every text here is fixed. Nothing of a pack or of this computer goes into it, apart
//! from the lists of packs and kinds of field, which come from the catalogue built in.

use super::arguments::{Argument, Arguments, Kind, schema};
use super::catalogue::{self, Catalogue};
use super::texts;
use crate::json::Json;
use nkb_core::boundary::{Content, DateNotation, MAX_LIMIT, Separator, Unit};

/// One tool.
pub(super) struct Tool {
    pub(super) name: &'static str,
    title: &'static str,
    about: &'static str,
    pub(super) arguments: &'static [Argument],
    /// The answer, or the sentence that says what to put right in the call.
    pub(super) run: fn(&Catalogue, &Arguments<'_>) -> Result<Json, String>,
}

const PAGE: Argument = Argument::new(
    "page",
    Kind::Whole(None),
    "Which page of a long answer to give. The first one when left out.",
);

pub(super) const TOOLS: [Tool; 7] = [
    Tool {
        name: "list_packs",
        title: "List the packs of test values",
        about: "List the packs of the catalogue: what each one is for, how many values it has and \
                which kinds of field they suit. Use it when it is not clear which pack or kind of \
                field to ask get_values for.",
        arguments: &[],
        run: catalogue::packs,
    },
    Tool {
        name: "get_values",
        title: "Get test values for a kind of field",
        about: "Get values that break software, for a kind of field, from one pack or both. Each \
                comes with what it breaks and what a correct application does with it, which is \
                what a test should assert. A long value comes as made_of: repeat each text as many \
                times as it says and join them. A counterstring_of N is a text of N characters in \
                which every star stands at the position the number before it names, such as \
                2*4*6*8*. A value with made_today_from holds a date that moves, so work it out in \
                the test. The values in pairs belong together: use both in one test.",
        arguments: &[
            Argument::new(
                "field",
                Kind::OneOf(Catalogue::kinds),
                "The kind of field being tested, or any when no other word fits. Values that suit \
                 every field come last.",
            ),
            Argument::new(
                "pack",
                Kind::OneOf(Catalogue::ids),
                "Only the values of this pack.",
            ),
            PAGE,
        ],
        run: catalogue::values,
    },
    Tool {
        name: "find_values",
        title: "Find test values by words",
        about: "Find values by words, such as: zero width, leap year, apostrophe. Every word has to \
                be in the name, the id, the tags or the kinds of field of a value. The answer also \
                names the packs that are about these words. The values are written as in get_values.",
        arguments: &[
            Argument::needed("words", Kind::Text, "The words to look for, in English."),
            PAGE,
        ],
        run: catalogue::found,
    },
    Tool {
        name: "boundary_values",
        title: "Make the values at a limit",
        about: "Make the values that test the limit a field states: just inside it, at it and just \
                outside it. Each says in within whether the field should take it, or null when that \
                depends on more than the limit. Give one rule: a length (max_length, min_length), a \
                range of numbers (min_number, max_number) or a range of dates (min_date, max_date).",
        arguments: &[
            Argument::new(
                "max_length",
                Kind::Whole(Some(MAX_LIMIT)),
                "The longest text the field takes.",
            ),
            Argument::new(
                "min_length",
                Kind::Whole(Some(MAX_LIMIT)),
                "The shortest text the field takes.",
            ),
            Argument::new(
                "unit",
                Kind::OneOf(|_| words(Unit::ALL, Unit::id)),
                "What the length is counted in: graphemes (what a person sees as characters, used \
                 when left out), code-points, utf16 (what JavaScript, Java and C# count) or bytes \
                 (of UTF-8).",
            ),
            Argument::new(
                "content",
                Kind::OneOf(|_| words(Content::ALL, Content::id)),
                "What the field takes: any text (used when left out), an e-mail address or a URL.",
            ),
            Argument::new(
                "min_number",
                Kind::Number,
                "The least number the field takes.",
            ),
            Argument::new(
                "max_number",
                Kind::Number,
                "The largest number the field takes.",
            ),
            Argument::new(
                "step",
                Kind::Number,
                "The step between two numbers the field takes, such as 0.01 for money.",
            ),
            Argument::new(
                "decimal_separator",
                Kind::OneOf(|_| words(Separator::ALL, Separator::id)),
                "The decimal sign the field takes. A dot when left out.",
            ),
            Argument::new(
                "min_date",
                Kind::Text,
                "The first day the field takes, written as 2026-12-31.",
            ),
            Argument::new(
                "max_date",
                Kind::Text,
                "The last day the field takes, written as 2026-12-31.",
            ),
            Argument::new(
                "date_format",
                Kind::OneOf(|_| words(DateNotation::ALL, DateNotation::id)),
                "How the field writes a date: iso is 2026-12-31 (used when left out), dotted is \
                 31.12.2026, day-first is 31/12/2026 and month-first is 12/31/2026.",
            ),
            PAGE,
        ],
        run: texts::boundary_values,
    },
    Tool {
        name: "inspect_text",
        title: "See what a text is made of",
        about: "Show what a text really holds: its length in each unit a limit may be counted in, \
                messages hidden in characters nobody sees, and every character other than plain \
                ASCII with its position, code point and name, and with unseen when a person cannot \
                see it. Use it for a text that looks right and does not work.",
        arguments: &[
            Argument::needed(
                "text",
                Kind::Text,
                "The text to look at, up to 200000 characters. Send it exactly, with JSON escapes \
                 for characters nobody sees.",
            ),
            PAGE,
        ],
        run: texts::inspect_text,
    },
    Tool {
        name: "compare_texts",
        title: "Find why two texts are not equal",
        about: "Compare two texts that look the same and say why they are not equal: hidden \
                characters, white space at an end, another way to write the same letter, or letters \
                of another alphabet. Lists each character that is only in one of them.",
        arguments: &[
            Argument::needed(
                "first",
                Kind::Text,
                "One text, up to 200000 characters, sent exactly.",
            ),
            Argument::needed(
                "second",
                Kind::Text,
                "The other text, up to 200000 characters, sent exactly.",
            ),
            PAGE,
        ],
        run: texts::compare_texts,
    },
    Tool {
        name: "check_pack",
        title: "Check a pack of test values",
        about: "Check a pack file of Naughty Keyboard against every rule of its format, as nkb lint \
                does, before the person saves it. Nothing is saved. The format is described at \
                https://naughtykeyboard.donislawdev.com/docs/write-a-pack/.",
        arguments: &[
            Argument::needed(
                "name",
                Kind::Text,
                "The name of the file without .toml. It has to be the id of the pack.",
            ),
            Argument::needed("toml", Kind::Text, "The whole text of the pack file."),
            PAGE,
        ],
        run: texts::check_pack,
    },
];

fn words<T, const N: usize>(all: [T; N], id: fn(T) -> &'static str) -> Vec<String> {
    all.into_iter().map(|one| id(one).to_owned()).collect()
}

pub(super) fn named(name: &str) -> Option<&'static Tool> {
    static ALL: [Tool; 7] = TOOLS;
    ALL.iter().find(|tool| tool.name == name)
}

/// The answer to `tools/list`. No tool changes anything, and none reaches past this
/// program, so an app has no reason to ask the person before a call.
pub(super) fn listed(catalogue: &Catalogue) -> Json {
    let tools = TOOLS.iter().map(|tool| {
        Json::object([
            ("name", Json::text(tool.name)),
            ("title", Json::text(tool.title)),
            ("description", Json::text(tool.about)),
            ("inputSchema", schema(tool.arguments, catalogue)),
            (
                "annotations",
                Json::object([
                    ("title", Json::text(tool.title)),
                    ("readOnlyHint", Json::Bool(true)),
                    ("destructiveHint", Json::Bool(false)),
                    ("idempotentHint", Json::Bool(true)),
                    ("openWorldHint", Json::Bool(false)),
                ]),
            ),
        ])
    });
    Json::Array(tools.collect())
}
