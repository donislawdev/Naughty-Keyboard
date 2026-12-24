//! A field of a page, as a test lays it out: the stand-in for the page the
//! tests of a press and the gallery of the side panel type into.

use std::cell::RefCell;

use nkb_adapters::i18n::browser::{Check, FieldRefusal, PageSaid};

use crate::field::{About, Declared, Field, ReadAgain, Revisited, Typed};
use crate::state::Way;

/// A field that keeps what `keeps` makes of what is typed, says what the page
/// declares and what the browser's checks fail on, and remembers what was
/// typed and how.
pub struct FakeField {
    pub refusal: Option<FieldRefusal>,
    pub kind: &'static str,
    /// Whether the value is set the way a page's code sets it.
    pub set: bool,
    /// What the field holds after `text` is typed: `None` for a field that is
    /// never read.
    pub keeps: fn(&str) -> Option<String>,
    /// What the field held before a value went in at the cursor.
    pub before: Option<&'static str>,
    pub declared: Declared,
    pub failed: Vec<Check>,
    pub message: &'static str,
    pub about: About,
    /// What the page says of the field as the value goes in.
    pub said: PageSaid,
    pub typed: RefCell<Vec<(String, Way)>>,
    /// What the field answers when a check of a form comes back to it: `None`
    /// for one that is no longer there to ask.
    pub again: Option<ReadAgain>,
    /// How long after the value it was asked again, each time.
    pub asked_again: RefCell<Vec<u32>>,
}

impl FakeField {
    /// A text field that keeps all it is given.
    pub fn keeping_all() -> Self {
        Self {
            refusal: None,
            kind: "text",
            set: false,
            keeps: |text| Some(text.to_owned()),
            before: None,
            declared: Declared::default(),
            failed: Vec::new(),
            message: "",
            about: About {
                tag: "input".to_owned(),
                ..About::default()
            },
            said: PageSaid::default(),
            typed: RefCell::default(),
            again: None,
            asked_again: RefCell::default(),
        }
    }

    /// No field a press may type into, for the reason `refusal` gives.
    pub fn refusing(refusal: FieldRefusal) -> Self {
        Self {
            refusal: Some(refusal),
            ..Self::keeping_all()
        }
    }

    /// What was typed into the field, in order.
    pub fn texts(&self) -> Vec<String> {
        self.typed
            .borrow()
            .iter()
            .map(|(text, _)| text.clone())
            .collect()
    }
}

impl Field for FakeField {
    fn focus(&self) -> Result<(), FieldRefusal> {
        self.refusal.clone().map_or(Ok(()), Err)
    }

    fn type_text(&self, text: &str, way: Way) -> Typed {
        self.typed.borrow_mut().push((text.to_owned(), way));
        Typed {
            kind: self.kind.to_owned(),
            set: self.set,
            heard: true,
            held: (self.keeps)(text).map(|held| held.encode_utf16().collect()),
            before: match way {
                Way::Replace => None,
                Way::Insert => self.before.map(|before| before.encode_utf16().collect()),
            },
            declared: self.declared.clone(),
            failed: self.failed.clone(),
            message: self.message.to_owned(),
            about: self.about.clone(),
            said: self.said.clone(),
            no_answer: false,
        }
    }
}

impl Revisited for FakeField {
    fn read_again(&self, after: u32) -> Option<ReadAgain> {
        self.asked_again.borrow_mut().push(after);
        self.again.clone()
    }
}
