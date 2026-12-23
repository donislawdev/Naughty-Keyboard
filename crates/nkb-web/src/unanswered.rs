//! A value that went to a page which gave no answer.
//!
//! # Why the press is run a second time
//!
//! A press runs in the page, beside the field, and the page's own code runs
//! with it: a handler that hangs on the value, or one that shows a message and
//! waits for a click, keeps the press from ever coming back (measured in Chrome
//! 159 and Firefox 162 on 2026-12-23). That is the very bug a tester looks for,
//! so the panel and the report block have to say it.
//!
//! So the background waits for a page only so long, and then runs the same
//! press here over a field that takes the value and answers nothing
//! ([`SilentPage`]). The value, its place in the pack and its report block come
//! out as they would have, and every line about the field says that no answer
//! came.
//!
//! # A page that answers after all
//!
//! A page that was only slow comes back with the session its own press left,
//! and that one knows what the field kept. It takes the place of the guess
//! ([`late`]), unless another value went out in between.

use nkb_adapters::i18n::browser::FieldRefusal;

use crate::field::{Field, Typed};
use crate::state::{Session, Way};

/// The field of a page that gave no answer: it takes the value, and nothing it
/// did with it is known.
pub struct SilentPage;

impl Field for SilentPage {
    fn focus(&self) -> Result<(), FieldRefusal> {
        Ok(())
    }

    fn type_text(&self, _text: &str, _way: Way) -> Typed {
        Typed {
            no_answer: true,
            ..Typed::default()
        }
    }
}

/// The session `session` with what the page answered late. `left` is the
/// session kept while the page was silent, and `answer` the one its press left.
///
/// Nothing pressed since: the page's own session, whole. Something pressed
/// since that sent no value: only what is known of the value changes, and the
/// place the tester moved to stays. `None` where another value went out.
pub fn late(session: Session, left: &Session, answer: Session) -> Option<Session> {
    if session == *left {
        return Some(answer);
    }
    (session.last.is_some() && session.last == left.last).then_some(Session {
        last: answer.last,
        ..session
    })
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::fake_field::FakeField;
    use nkb_core::hotkeys::HotkeyAction;

    fn press(session: &Session, action: HotkeyAction, field: &dyn Field) -> Session {
        Session::read(&crate::press_with(
            ("", "", &session.write()),
            action.id(),
            field,
            ("http://shop.test/form", "Firefox 161"),
            20_000,
        ))
    }

    fn next(session: &Session, field: &dyn Field) -> Session {
        press(session, HotkeyAction::NextValue, field)
    }

    #[test]
    fn a_value_sent_to_a_silent_page_is_the_last_one_and_says_no_answer_came() {
        let answered = next(&Session::default(), &FakeField::keeping_all());
        let silent = next(&Session::default(), &SilentPage);
        assert_eq!(
            silent.place, answered.place,
            "the pack goes on the same way"
        );
        let (last, known) = (
            silent.last.expect("a value went out"),
            answered.last.expect("a value went out"),
        );
        assert_eq!(last.reference, known.reference);
        assert_eq!(last.shown.preview, known.shown.preview);
        assert_eq!(last.shown.target, "into a field on http://shop.test/form");
        let kept = last.shown.kept.expect("a verdict");
        assert_eq!(kept.pill.text, "no answer");
        assert!(kept.notes.is_empty() && kept.page.is_empty(), "{kept:?}");
        assert!(
            !last
                .shown
                .pills
                .iter()
                .any(|pill| pill.text == "field replaced"),
            "nothing says the field was replaced: {:?}",
            last.shown.pills
        );
        assert!(
            last.report
                .contains("Page said: not known - the page gave no answer"),
            "{}",
            last.report
        );
    }

    #[test]
    fn a_late_answer_takes_the_place_of_the_guess() {
        let left = next(&Session::default(), &SilentPage);
        let answer = next(&Session::default(), &FakeField::keeping_all());
        assert_eq!(
            late(left.clone(), &left, answer.clone()),
            Some(answer.clone())
        );

        // The tester walked the pack while the page was silent.
        let moved = press(&left, HotkeyAction::SkipValue, &SilentPage);
        assert_ne!(moved.place, left.place);
        let now = late(moved.clone(), &left, answer.clone()).expect("the same value");
        assert_eq!((now.last, now.place), (answer.last, moved.place));
    }

    #[test]
    fn a_late_answer_changes_nothing_once_another_value_went_out() {
        let left = next(&Session::default(), &SilentPage);
        let answer = next(&Session::default(), &FakeField::keeping_all());
        let since = next(&left, &FakeField::keeping_all());
        assert_eq!(late(since, &left, answer.clone()), None);
        assert_eq!(late(Session::default(), &left, answer), None);
    }
}
