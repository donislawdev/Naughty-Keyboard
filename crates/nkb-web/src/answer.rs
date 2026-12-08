//! What the page says of the field a value went into, read again after the
//! press: half a second after it, and when the report block is copied
//! (`D209` pkt 15).
//!
//! # Why again, and from the press's own session
//!
//! A page answers when its code has the time - at once, after the event, after
//! a pause in the typing, when the focus leaves the field - and the press reads
//! only what stands at once. So the extension's script in the page keeps the
//! field the last value there went into, with the session that press left, and
//! reads the page's answer when the background asks ([`answered`]). The
//! background keeps it only where the value that went out last is still that
//! one ([`kept`]): a value typed since, in this tab or another, is not what
//! the page answered.
//!
//! What it reads is the field adapter's (`extension/src/field.js`): an
//! attribute and the text of the elements the field names, never what a
//! field holds.

use nkb_adapters::i18n::browser::{PageSaid, page_note};
use nkb_adapters::report_text::with_page_said;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::json::Object;
use crate::state::{LastSent, Session};

#[wasm_bindgen]
extern "C" {
    /// What the field adapter reads of the page's answer about one field
    /// (`answerOf` in `extension/src/field.js`), behind methods named as here.
    pub type PageAnswer;

    /// The field's `aria-invalid` as the page wrote it, empty where it wrote
    /// none.
    #[wasm_bindgen(method)]
    fn invalid(this: &PageAnswer) -> String;

    /// The text of the elements the field's `aria-errormessage` names.
    #[wasm_bindgen(method)]
    fn error(this: &PageAnswer) -> String;

    /// The text of the elements the field's `aria-describedby` names.
    #[wasm_bindgen(method)]
    fn described(this: &PageAnswer) -> String;
}

/// What `answer` reads of the page, `after` milliseconds after the value went
/// in, or as it went in where `after` is `None`.
pub fn read(answer: &PageAnswer, after: Option<u32>) -> PageSaid {
    PageSaid::read(
        &answer.invalid(),
        || answer.error(),
        answer.described(),
        after,
    )
}

/// What the page said, as JSON text for the tests on pages: `invalid` - `no`,
/// `yes`, `grammar` or `spelling` - `error` and `described`.
pub fn said_json(said: &PageSaid) -> String {
    Object::new()
        .text("invalid", said.invalid.word())
        .text("error", &said.error)
        .text("described", &said.described)
        .close()
}

/// The value that went out last, saying `said` in the panel and in its report
/// block.
fn saying(last: &mut LastSent, said: &PageSaid) {
    last.report = with_page_said(&last.report, said);
    if let Some(kept) = last.shown.kept.as_mut() {
        kept.page = page_note(said).unwrap_or_default();
    }
}

/// The session `left` - the one the press that typed a value left - with what
/// the page says of the field it went into. `None` where it holds no value
/// that went out.
pub fn answered(mut left: Session, said: &PageSaid) -> Option<Session> {
    saying(left.last.as_mut()?, said);
    Some(left)
}

/// The value that went out, without what the page said of it: what tells one
/// value sent from another, read whenever the page was asked.
fn bare(last: &LastSent) -> LastSent {
    let mut bare = last.clone();
    saying(&mut bare, &PageSaid::default());
    bare
}

/// The session with the page's answer of `answered` ([`answered`]) kept: its
/// value that went out, where that is the value `session` holds as the last
/// one - the same value, typed the same way into the same field. `None` where
/// another value went out since, or none did.
pub fn kept(mut session: Session, answered: &Session) -> Option<Session> {
    let (last, answer) = (session.last.as_mut()?, answered.last.as_ref()?);
    if bare(last) != bare(answer) {
        return None;
    }
    *last = answer.clone();
    Some(session)
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::fake_field::FakeField;
    use nkb_adapters::i18n::browser::Invalid;
    use nkb_core::hotkeys::HotkeyAction;

    fn typed(session: &str, field: &FakeField) -> Session {
        Session::read(&crate::press_with(
            "",
            session,
            HotkeyAction::NextValue.id(),
            field,
            ("http://shop.test/form", "Firefox 161"),
            20_000,
        ))
    }

    fn invalid(error: &str, after: u32) -> PageSaid {
        PageSaid {
            invalid: Invalid::Yes,
            error: error.to_owned(),
            described: String::new(),
            after: Some(after),
        }
    }

    fn page_line(session: &Session) -> String {
        let last = session.last.as_ref().expect("a value went out");
        last.report
            .lines()
            .find(|line| line.starts_with("Page said:"))
            .expect("the line")
            .to_owned()
    }

    #[test]
    fn the_page_s_later_answer_is_kept_in_the_panel_and_in_the_block() {
        let field = FakeField::keeping_all();
        let left = typed("", &field);
        let answer = answered(left.clone(), &invalid("Too long", 512)).expect("a value");
        let now = kept(left.clone(), &answer).expect("the same value");
        assert_eq!(
            page_line(&now),
            "Page said: marked invalid · error message \"Too long\" · read 0.5 s after the value went in"
        );
        let note = now
            .last
            .as_ref()
            .and_then(|last| last.shown.kept.as_ref())
            .map(|kept| kept.page.clone());
        assert_eq!(
            note.as_deref(),
            Some(
                "The page marks the field invalid: \"Too long\" (read 0.5 s after the value went in)."
            )
        );
        // A later answer takes the place of an earlier one, and of the
        // silence the press read.
        let later = answered(left.clone(), &invalid("Still too long", 9_000)).expect("a value");
        let again = kept(now, &later).expect("the same value still");
        assert!(page_line(&again).contains("Still too long"));
        assert!(page_line(&again).ends_with("read 9.0 s after the value went in"));
        // Nothing else of the session changes.
        assert_eq!(again.place, left.place);
        assert_eq!(again.said, left.said);
    }

    #[test]
    fn an_answer_about_a_value_that_is_no_longer_the_last_is_not_kept() {
        let field = FakeField::keeping_all();
        let first = typed("", &field);
        let second = typed(&first.write(), &field);
        let late = answered(first, &invalid("About the first", 500)).expect("a value");
        assert_eq!(kept(second.clone(), &late), None);
        // Nor where nothing went out, or the answer is about nothing.
        assert_eq!(kept(Session::default(), &late), None);
        assert_eq!(kept(second, &Session::default()), None);
        assert_eq!(answered(Session::default(), &invalid("x", 1)), None);
    }

    #[test]
    fn a_walk_in_the_pack_since_leaves_the_last_value_and_its_answer() {
        // The tester typed a value, then stepped back in the panel: the place
        // and what was said changed, the value that went out last did not.
        let field = FakeField::keeping_all();
        let first = typed("", &field);
        let walked = Session {
            place: None,
            said: Vec::new(),
            ..first.clone()
        };
        let late = answered(first, &invalid("x", 500)).expect("a value");
        let now = kept(walked, &late).expect("the same value");
        assert_eq!(now.place, None, "and the walk stays");
    }
}
