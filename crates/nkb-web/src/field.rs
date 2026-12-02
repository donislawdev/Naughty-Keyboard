//! The field of the page a press types into, as the press sees it: found or
//! refused, typed into, and what it kept read back.
//!
//! # A trait, and the page's field behind it
//!
//! A press runs in the extension's script in the page, where the field is an
//! element only JavaScript can touch. The script hands the press an object
//! that answers for the field ([`PageField`]), and the press reaches it
//! through [`Field`] alone. So the tests of the press run natively, with a
//! field of their own, and the page's field exists only in the browser: called
//! anywhere else, its methods stop the program.
//!
//! What the object reads is the field adapter's (`extension/src/field.js`),
//! whose closed list of what a script in a page may name `extension/build.py`
//! holds. It never reads what a password field holds: [`Typed::held`] is
//! `None` for one.

use nkb_adapters::i18n::browser::{Check, FieldRefusal};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::state::Way;

/// A field of a page, as a press uses it.
pub trait Field {
    /// Whether something that takes typing holds the focus, or why not.
    ///
    /// # Errors
    ///
    /// [`FieldRefusal`] says why nothing would be typed.
    fn focus(&self) -> Result<(), FieldRefusal>;

    /// Types `text` the way `way` says, and reads back what the field holds,
    /// what the page declares about it and what the browser's checks say.
    fn type_text(&self, text: &str, way: Way) -> Typed;
}

/// What came of typing into the field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Typed {
    /// The field's kind: the `type` of an `input`, `textarea`, or `editable`.
    pub kind: String,
    /// Whether the value was set the way a page's code sets it, in a field of
    /// a kind the browser does not type into: a date, a colour, a slider.
    pub set: bool,
    /// Whether the page heard the edit as input.
    pub heard: bool,
    /// What the field holds now, in UTF-16 code units, read once to compare it
    /// with the value and kept no longer. `None` for a password field, which
    /// is never read.
    pub held: Option<Vec<u16>>,
    pub declared: Declared,
    /// The browser's own checks that fail on what the field holds.
    pub failed: Vec<Check>,
    /// What the browser says of them, in the tester's language.
    pub message: String,
}

/// What the page declares about the field: its attributes, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Declared {
    pub max_length: Option<u32>,
    /// Every declaration in the order [`DECLARATIONS`] names them, with its
    /// value as the page wrote it.
    pub all: Vec<(&'static str, String)>,
}

/// The attributes of a form field a press reads, by their names in HTML. The
/// names stay HTML's in every language: they are what a developer finds in
/// the page.
pub const DECLARATIONS: [&str; 9] = [
    "maxlength",
    "minlength",
    "pattern",
    "min",
    "max",
    "step",
    "required",
    "inputmode",
    "autocomplete",
];

impl Declared {
    /// The declarations `read` gives, by name: what the page wrote, or `None`
    /// where it declares nothing.
    pub fn from(read: impl Fn(&str) -> Option<String>) -> Self {
        let all: Vec<(&'static str, String)> = DECLARATIONS
            .into_iter()
            .filter_map(|name| read(name).map(|value| (name, value)))
            .collect();
        let max_length = all
            .iter()
            .find(|(name, _)| *name == "maxlength")
            .and_then(|(_, value)| value.parse().ok());
        Self { max_length, all }
    }
}

/// The refusal a script names with `word`, and `detail` where it carries one.
/// A word this module does not know reads as nothing that takes typing.
pub fn refusal_of(word: &str, detail: &str) -> FieldRefusal {
    let detail = detail.to_owned();
    match word {
        "not-text" => FieldRefusal::NotText { kind: detail },
        "disabled" => FieldRefusal::Disabled,
        "read-only" => FieldRefusal::ReadOnly,
        "other-origin-frame" => FieldRefusal::OtherOriginFrame { origin: detail },
        "no-access" => FieldRefusal::NoAccess,
        "not-granted" => FieldRefusal::NotGranted,
        "module" => FieldRefusal::Module { detail },
        "no-tab" => FieldRefusal::NoTab,
        _ => FieldRefusal::NoField,
    }
}

#[wasm_bindgen]
extern "C" {
    /// The object the extension's script in the page hands a press: the field
    /// adapter behind methods named as here.
    pub type PageField;

    /// Finds the field: an empty word when there is one to type into, and
    /// otherwise the word of why not.
    #[wasm_bindgen(method)]
    fn find(this: &PageField) -> String;

    /// What a refusal carries: the kind of a field that takes no text, the
    /// origin of a frame the extension may not enter.
    #[wasm_bindgen(method)]
    fn detail(this: &PageField) -> String;

    /// Types `text`, in place of all the field holds when `replace`, and says
    /// whether the page heard it as input.
    #[wasm_bindgen(method)]
    fn put(this: &PageField, text: &str, replace: bool) -> bool;

    #[wasm_bindgen(method)]
    fn kind(this: &PageField) -> String;

    /// Whether the value was set rather than typed.
    #[wasm_bindgen(method)]
    fn was_set(this: &PageField) -> bool;

    /// What the field holds, as UTF-16 code units - nothing for a password
    /// field.
    #[wasm_bindgen(method)]
    fn held(this: &PageField) -> Option<Vec<u16>>;

    /// The value of the attribute `name` of [`DECLARATIONS`], or nothing.
    #[wasm_bindgen(method)]
    fn declared(this: &PageField, name: &str) -> Option<String>;

    /// The names of the browser's checks that fail, apart by spaces.
    #[wasm_bindgen(method)]
    fn failed(this: &PageField) -> String;

    /// What the browser says of a failed check.
    #[wasm_bindgen(method)]
    fn message(this: &PageField) -> String;
}

impl Field for PageField {
    fn focus(&self) -> Result<(), FieldRefusal> {
        let word = self.find();
        if word.is_empty() {
            Ok(())
        } else {
            Err(refusal_of(&word, &self.detail()))
        }
    }

    fn type_text(&self, text: &str, way: Way) -> Typed {
        let heard = self.put(text, way == Way::Replace);
        Typed {
            kind: self.kind(),
            set: self.was_set(),
            heard,
            held: self.held(),
            declared: Declared::from(|name| self.declared(name)),
            failed: self
                .failed()
                .split_whitespace()
                .filter_map(Check::from_name)
                .collect(),
            message: self.message(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_word_of_the_scripts_is_read_and_an_unknown_one_is_no_field() {
        assert_eq!(
            refusal_of("other-origin-frame", "https://pay.example"),
            FieldRefusal::OtherOriginFrame {
                origin: "https://pay.example".to_owned()
            }
        );
        assert_eq!(
            refusal_of("not-text", "checkbox"),
            FieldRefusal::NotText {
                kind: "checkbox".to_owned()
            }
        );
        for (word, refusal) in [
            ("disabled", FieldRefusal::Disabled),
            ("read-only", FieldRefusal::ReadOnly),
            ("no-access", FieldRefusal::NoAccess),
            ("not-granted", FieldRefusal::NotGranted),
            ("no-tab", FieldRefusal::NoTab),
            ("no-field", FieldRefusal::NoField),
            ("something-new", FieldRefusal::NoField),
        ] {
            assert_eq!(refusal_of(word, ""), refusal, "{word}");
        }
    }

    #[test]
    fn the_declarations_keep_the_page_s_order_and_the_limit_is_read_as_a_number() {
        let declared = Declared::from(|name| match name {
            "required" => Some(String::new()),
            "maxlength" => Some("50".to_owned()),
            _ => None,
        });
        assert_eq!(declared.max_length, Some(50));
        assert_eq!(
            declared.all,
            [("maxlength", "50".to_owned()), ("required", String::new())]
        );
        let odd = Declared::from(|name| (name == "maxlength").then(|| "lots".to_owned()));
        assert_eq!(odd.max_length, None);
    }
}
