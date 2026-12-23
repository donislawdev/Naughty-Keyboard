//! A text of an exact length, made as the program makes the values of a length limit
//! ([`nkb_core::boundary::length`]).

use nkb_adapters::json::Object;
use nkb_core::boundary::{FieldRule, Fill, Limit, MadeValue, Unit, values};

use crate::item;

pub fn answer(length: u32, unit: &str, fill: &str) -> Option<String> {
    let unit = Unit::parse(unit)?;
    let fill = Fill::ALL.into_iter().find(|one| one.id() == fill)?;
    let limit = Limit::new(unit, None, Some(length)).ok()?;
    let made = values(FieldRule::Length(limit)).into_iter().find(|value| {
        matches!(value, MadeValue::Length(made)
                if made.fill() == Some(fill) && made.length() == length)
    })?;
    let text = made.body().materialise().ok()?;
    Some(
        Object::new()
            .raw("counts", &item::sizes(made.sizes()))
            .text("text", &text)
            .close(),
    )
}

#[cfg(test)]
mod tests {
    use nkb_core::boundary::MAX_LIMIT;

    use super::*;

    #[test]
    fn a_text_is_as_long_as_asked_in_the_unit_asked_for() {
        let counted = answer(12, "code-points", "counterstring").unwrap_or_default();
        assert!(counted.contains("\"code_points\":12,"), "{counted}");
        assert!(counted.ends_with("\"text\":\"*3*5*7*9*12*\"}"), "{counted}");
        // Fifty-one bytes of a letter that has two: one plain letter, then twenty-five.
        let odd = answer(51, "bytes", "two-byte").unwrap_or_default();
        assert!(
            odd.contains("\"code_points\":26,\"utf16\":26,\"bytes\":51"),
            "{odd}"
        );
        assert!(odd.contains("\"text\":\"a\u{142}\u{142}"), "{odd}");
    }

    #[test]
    fn what_cannot_be_made_is_no_answer() {
        for (length, unit, fill) in [
            (0, "bytes", "letters"),
            (MAX_LIMIT + 1, "bytes", "letters"),
            (3, "bytes", "four-byte"),
            (5, "words", "letters"),
            (5, "bytes", "email"),
        ] {
            assert_eq!(answer(length, unit, fill), None, "{length} {unit} {fill}");
        }
        assert!(answer(MAX_LIMIT, "bytes", "letters").is_some());
    }
}
