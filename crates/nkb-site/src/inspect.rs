//! The hidden characters of a text ([`nkb_core::hidden`]) as a page draws them: each
//! kind once with how many there are, the text with a mark where each one stands, and
//! the text without them.

use std::collections::BTreeMap;

use nkb_adapters::json::{Object, array, quote};
use nkb_core::hidden::{Fate, Hidden, Needed, cleaned, hidden, messages};
use nkb_core::inspect::Described;
use nkb_core::inspect::{Item, describe, summary};
use nkb_core::preview::ShapeFact;

use crate::item;

/// How much of a text is drawn with marks. The rest is counted and said, and every
/// hidden character of the whole text is in the list and in the numbers.
const MOST_DRAWN: usize = 20_000;

/// How many pieces the drawn text may have. Each mark is an element of its own on the page.
const MOST_PIECES: usize = 4_000;

/// One kind of hidden character that meets one fate.
struct Kind {
    what: Described,
    fate: Fate,
    count: usize,
    first: usize,
}

pub fn answer(items: &[Item]) -> String {
    let found = hidden(items);
    let (kinds, kind_of) = kinds(&found);
    let without = cleaned(items, &found);
    let (drawn, left) = marked(items, &found, &kind_of);
    let counted = |is: fn(Fate) -> bool| found.iter().filter(|one| is(one.fate)).count();
    let summary = summary(items);
    let stands = |fact| summary.shape.contains(&fact);
    Object::new()
        .raw("counts", &item::counts(&summary))
        .flag("leading_space", stands(ShapeFact::LeadingSpace))
        .flag("trailing_space", stands(ShapeFact::TrailingSpace))
        .number("removed", counted(|fate| fate == Fate::Removed))
        .number(
            "replaced",
            counted(|fate| matches!(fate, Fate::Space | Fate::LineBreak)),
        )
        .number("kept", counted(|fate| matches!(fate, Fate::Kept(_))))
        .raw("hidden", &array(kinds.iter().map(kind_json)))
        .raw(
            "messages",
            &array(messages(&found).iter().map(|message| {
                Object::new()
                    .number("at", message.at + 1)
                    .text("text", &message.text)
                    .close()
            })),
        )
        .raw("marked", &array(drawn))
        .number("not_drawn", left)
        .text("cleaned", &text_of(&without))
        .close()
}

const fn fate_id(fate: Fate) -> &'static str {
    match fate {
        Fate::Removed => "removed",
        Fate::Space => "space",
        Fate::LineBreak => "line-break",
        Fate::Kept(Needed::Emoji) => "kept-emoji",
        Fate::Kept(Needed::Script) => "kept-script",
    }
}

fn describe_item(item: Item) -> Described {
    match item {
        Item::Scalar(character) => describe(character),
        Item::LoneSurrogate(unit) => Described::LoneSurrogate(unit),
        Item::BadByte(byte) => Described::BadByte(byte),
    }
}

/// The kinds in the order they first appear, and which kind each hidden character is of.
fn kinds(found: &[Hidden]) -> (Vec<Kind>, Vec<usize>) {
    let mut kinds: Vec<Kind> = Vec::new();
    let mut known = BTreeMap::new();
    let kind_of = found
        .iter()
        .map(|one| {
            let at = *known
                .entry((one.item, fate_id(one.fate)))
                .or_insert(kinds.len());
            if let Some(kind) = kinds.get_mut(at) {
                kind.count += 1;
            } else {
                kinds.push(Kind {
                    what: describe_item(one.item),
                    fate: one.fate,
                    count: 1,
                    first: one.at + 1,
                });
            }
            at
        })
        .collect();
    (kinds, kind_of)
}

fn kind_json(kind: &Kind) -> String {
    item::described(&kind.what)
        .text("fate", fate_id(kind.fate))
        .number("count", kind.count)
        .number("first", kind.first)
        .close()
}

/// The start of the text in pieces - a string for what can be read, the number of its
/// kind for each hidden character - and how many characters come after the last piece.
fn marked(items: &[Item], found: &[Hidden], kind_of: &[usize]) -> (Vec<String>, usize) {
    let mut pieces = Vec::new();
    let mut run = String::new();
    let mut marks = found.iter().zip(kind_of).peekable();
    let mut drawn = 0;
    for (at, &item) in items.iter().take(MOST_DRAWN).enumerate() {
        if let Some((_, kind)) = marks.next_if(|(one, _)| one.at == at) {
            if pieces.len() >= MOST_PIECES {
                break;
            }
            if !run.is_empty() {
                pieces.push(quote(&run));
                run.clear();
            }
            pieces.push(kind.to_string());
        } else if let Item::Scalar(character) = item {
            run.push(character);
        }
        drawn = at + 1;
    }
    if !run.is_empty() {
        pieces.push(quote(&run));
    }
    (pieces, items.len() - drawn)
}

/// The text of items that are all characters, which is what is left without the hidden.
fn text_of(items: &[Item]) -> String {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Scalar(character) => Some(*character),
            Item::BadByte(_) | Item::LoneSurrogate(_) => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use nkb_core::inspect::items_of_utf16;

    use super::*;

    fn asked(text: &str) -> String {
        answer(&items_of_utf16(&text.encode_utf16().collect::<Vec<_>>()))
    }

    #[test]
    fn a_plain_text_has_nothing_hidden_and_comes_back_as_it_was() {
        assert_eq!(
            asked("caf\u{E9} "),
            "{\"counts\":{\"graphemes\":5,\"code_points\":5,\"utf16\":5,\"bytes\":6},\
             \"leading_space\":false,\"trailing_space\":true,\"removed\":0,\"replaced\":0,\
             \"kept\":0,\"hidden\":[],\"messages\":[],\"marked\":[\"caf\u{E9} \"],\
             \"not_drawn\":0,\"cleaned\":\"caf\u{E9} \"}"
        );
    }

    #[test]
    fn each_kind_is_listed_once_and_marked_where_it_stands() {
        let answer = asked("a\u{200B}b\u{A0}c\u{200B}");
        for part in [
            "\"removed\":2,\"replaced\":1,\"kept\":0",
            "{\"code_point\":\"U+200B\",\"name\":\"ZERO WIDTH SPACE\",\"fate\":\"removed\",\
             \"count\":2,\"first\":2}",
            "{\"code_point\":\"U+00A0\",\"name\":\"NO-BREAK SPACE\",\"fate\":\"space\",\
             \"count\":1,\"first\":4}",
            "\"marked\":[\"a\",0,\"b\",1,\"c\",0]",
            "\"cleaned\":\"ab c\"",
        ] {
            assert!(answer.contains(part), "{part} in {answer}");
        }
    }

    #[test]
    fn a_joiner_of_an_emoji_and_one_in_a_word_are_two_kinds() {
        let answer = asked("\u{1F468}\u{200D}\u{1F469} pass\u{200D}word");
        assert!(answer.contains("\"fate\":\"kept-emoji\",\"count\":1,\"first\":2"));
        assert!(answer.contains("\"fate\":\"removed\",\"count\":1,\"first\":9"));
    }

    #[test]
    fn a_surrogate_alone_is_named_and_goes() {
        let answer = answer(&items_of_utf16(&[0x61, 0xD83D, 0x62]));
        assert!(answer.contains("\"code_point\":\"U+D83D\",\"name\":\"<surrogate-D83D>\""));
        assert!(answer.contains("\"cleaned\":\"ab\""), "{answer}");
        assert!(answer.contains("\"code_points\":3,\"utf16\":3"), "{answer}");
    }

    #[test]
    fn a_byte_and_the_character_of_the_same_number_are_two_kinds() {
        let answer = answer(&[Item::Scalar('\u{80}'), Item::BadByte(0x80)]);
        assert_eq!(answer.matches("\"count\":1").count(), 2, "{answer}");
        assert!(answer.contains("\"marked\":[0,1]"), "{answer}");
    }

    #[test]
    fn a_long_text_is_drawn_to_a_limit_and_answered_whole() {
        let long = "a".repeat(MOST_DRAWN) + "b\u{200B}c";
        let answer = asked(&long);
        assert!(answer.contains("\"not_drawn\":3"));
        assert!(answer.contains("\"removed\":1"));
        assert!(answer.ends_with("abc\"}"));

        let dense = "\u{200B}".repeat(MOST_PIECES + 7);
        let answer = asked(&dense);
        assert!(answer.contains("\"not_drawn\":7,"), "{answer}");
    }
}
