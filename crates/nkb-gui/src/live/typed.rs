//! The words about a value that has just been typed, for the window that is
//! not the palette: the main one, whose start page has a box it may have gone
//! into.

use nkb_app::Outcome;
use nkb_core::report::Arrival;
use nkb_core::text::{SHOWN_EXPLANATION, SHOWN_NAME, shown_prose};

use super::{MainNews, Told};

/// What the start page hears of a press: the value typed, or `None` when
/// nothing was - and for a value on the clipboard, which waits for a paste its
/// box does not take. A value cut short is named too, because its beginning is
/// in the box.
pub(super) fn typed(outcome: &Outcome) -> Option<Told> {
    let sent = outcome.sent.as_ref()?;
    (sent.arrival != Arrival::OnClipboard).then(|| {
        Told::Main(MainNews::Typed {
            name: shown_prose(&sent.facts.name, SHOWN_NAME),
            breaks: breaks_line(sent.breaks.as_deref()),
        })
    })
}

/// What a value breaks, escaped and cut like any prose of a pack - empty where
/// the pack says nothing.
pub(super) fn breaks_line(breaks: Option<&str>) -> String {
    breaks
        .map(|breaks| shown_prose(breaks, SHOWN_EXPLANATION))
        .unwrap_or_default()
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::super::test_kit::{a_sent, an_outcome};
    use super::*;
    use nkb_app::advance_sequence::Sent;

    fn told_of(arrival: Arrival, breaks: Option<&str>) -> Option<Told> {
        let sent = Sent {
            arrival,
            breaks: breaks.map(Box::from),
            ..a_sent()
        };
        typed(&an_outcome(Some(sent), Vec::new()))
    }

    /// `UX-GUI-104`: named when its keys went to the window in front, cut short
    /// included, and not when it only reached the clipboard - the box of the start
    /// page takes no paste, so a name there would be of a value that is not in it.
    #[test]
    fn a_typed_value_is_named_and_one_on_the_clipboard_is_not() {
        let named = |breaks: &str| {
            Some(Told::Main(MainNews::Typed {
                name: a_sent().facts.name,
                breaks: breaks.to_owned(),
            }))
        };
        assert_eq!(told_of(Arrival::Whole, Some("Trims.")), named("Trims."));
        assert_eq!(told_of(Arrival::Whole, None), named(""));
        let cut_short = Arrival::Interrupted {
            units_sent: 1,
            units_expected: 7,
        };
        assert_eq!(told_of(cut_short, Some("Trims.")), named("Trims."));
        assert_eq!(told_of(Arrival::OnClipboard, Some("Trims.")), None);
        assert_eq!(typed(&an_outcome(None, Vec::new())), None);
    }

    /// The prose of a pack from a folder may come from a stranger (`D173`).
    #[test]
    fn what_a_value_breaks_is_escaped_and_cut() {
        let long = format!("a\nb{}", "x".repeat(SHOWN_EXPLANATION));
        let shown = breaks_line(Some(&long));
        assert!(!shown.contains('\n'), "{shown}");
        assert!(shown.ends_with('\u{2026}'), "{shown}");
        assert_eq!(breaks_line(None), "");
    }
}
