//! Two texts side by side ([`nkb_core::compare`]) as a page draws them.

use nkb_adapters::json::{Object, array};
use nkb_core::compare::{Change, Verdict, compare};
use nkb_core::inspect::{Item, Row, summary};

use crate::item;

pub fn answer(first: &[Item], second: &[Item]) -> String {
    let compared = compare(first, second);
    Object::new()
        .text("verdict", verdict_id(compared.verdict))
        .number("same_start", compared.same_start)
        .raw("first", &item::counts(&summary(first)))
        .raw("second", &item::counts(&summary(second)))
        .or_null(
            "changes",
            compared
                .changes
                .map(|changes| array(changes.iter().map(change_json))),
        )
        .close()
}

/// The verdicts by the names the document of `nkb tool compare` gives them.
const fn verdict_id(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Identical => "identical",
        Verdict::SameAfterNfc => "same-after-nfc",
        Verdict::SameAfterNfkc => "same-after-nfkc",
        Verdict::WhiteSpaceAtEnds => "white-space-at-ends",
        Verdict::Invisible => "invisible-characters",
        Verdict::Different => "different",
    }
}

fn change_json(change: &Change) -> String {
    let rows = |rows: &[Row]| array(rows.iter().map(row_json));
    Object::new()
        .raw("first", &rows(&change.first))
        .raw("second", &rows(&change.second))
        .close()
}

fn row_json(row: &Row) -> String {
    item::described(&row.what)
        .number("position", row.position)
        .close()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(first: &str, second: &str) -> String {
        let items = |text: &str| text.chars().map(Item::Scalar).collect::<Vec<_>>();
        answer(&items(first), &items(second))
    }

    #[test]
    fn two_texts_that_look_alike_are_told_apart_and_why() {
        let cases = [
            ("same", "same", "identical"),
            ("caf\u{E9}", "cafe\u{301}", "same-after-nfc"),
            ("\u{FB01}n", "fin", "same-after-nfkc"),
            ("name", "name ", "white-space-at-ends"),
            ("na\u{200B}me", "name", "invisible-characters"),
            ("p\u{430}y", "pay", "different"),
        ];
        for (first, second, verdict) in cases {
            let answer = asked(first, second);
            assert!(
                answer.starts_with(&format!("{{\"verdict\":\"{verdict}\"")),
                "{answer}"
            );
        }
    }

    #[test]
    fn a_change_names_the_characters_of_both_texts() {
        let answer = asked("p\u{430}y", "pay");
        assert!(
            answer.ends_with(
                "\"changes\":[{\"first\":[{\"code_point\":\"U+0430\",\
                 \"name\":\"CYRILLIC SMALL LETTER A\",\"character\":\"\u{430}\",\"position\":2}],\
                 \"second\":[{\"code_point\":\"U+0061\",\"name\":\"LATIN SMALL LETTER A\",\
                 \"character\":\"a\",\"position\":2}]}]}"
            ),
            "{answer}"
        );
    }

    #[test]
    fn texts_too_different_to_list_say_so() {
        let answer = asked(&"a".repeat(2000), &"b".repeat(2000));
        assert!(answer.ends_with("\"changes\":null}"), "{answer}");
    }
}
