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

use nkb_adapters::i18n::browser::{Check, FieldRefusal, PageSaid};
use nkb_core::boundary::date::parse_day;
use nkb_core::boundary::{
    Content, DateNotation, DateRange, Decimal, FieldRule, Limit, NumberRange, Separator, Sizes,
    Unit,
};
use nkb_core::inspect::items_of_utf16;
use nkb_core::kept::{Kept, kept};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::answer::{PageAnswer, said_json};
use crate::json::{Object, texts};
use crate::rule::{bound, number, whole};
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

/// A field a check of a whole form comes back to, once every field has its
/// value.
pub trait Revisited: Field {
    /// What the field holds and what is said of it now, `after` milliseconds
    /// after the value went in. `None` where the field is no longer there to
    /// ask.
    fn read_again(&self, after: u32) -> Option<ReadAgain>;
}

/// What a field answers when a check of a whole form comes back to it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadAgain {
    /// As [`Typed::held`].
    pub held: Option<Vec<u16>>,
    pub failed: Vec<Check>,
    pub message: String,
    pub said: PageSaid,
}

/// A field as a check of a whole form finds it, before anything is typed: what
/// its value is chosen by, and what the panel calls it meanwhile.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Asked {
    pub kind: String,
    pub declared: Declared,
    pub about: About,
}

impl Asked {
    /// What `field` says of itself, or `None` where nothing takes typing there.
    pub fn of(field: &PageField) -> Option<Self> {
        if !field.find().is_empty() {
            return None;
        }
        Some(Self {
            kind: field.kind(),
            declared: Declared::from(|name| field.declared(name)),
            about: field.about(),
        })
    }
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
    /// What the field held before a value went in at the cursor, read once to
    /// tell the value apart from the text around it ([`inserted`]). `None`
    /// where the value took the place of all the field held, and for a
    /// password field.
    pub before: Option<Vec<u16>>,
    pub declared: Declared,
    /// The browser's own checks that fail on what the field holds.
    pub failed: Vec<Check>,
    /// What the browser says of them, in the tester's language.
    pub message: String,
    pub about: About,
    /// What the page says of the field as the value went in: marked invalid,
    /// its error message, its description (`answer.rs`).
    pub said: PageSaid,
    /// Whether the page gave no answer at all: then nothing above was read
    /// (`unanswered.rs`).
    pub no_answer: bool,
}

/// What the field is called and how the page shows it, read before a value
/// goes in: the field as the report block and the panel name it (plan 3.1).
/// Never what the field holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct About {
    /// The element's name in HTML: `input`, `textarea`, or the element a page
    /// made editable.
    pub tag: String,
    /// The field's label as the page gives it: the text of the elements its
    /// `aria-labelledby` names, its `aria-label`, its `label` elements or its
    /// `placeholder`, the first that says something.
    pub label: String,
    /// Its `id` and `name` attributes, empty where it has none.
    pub id: String,
    pub name: String,
    /// The `text-transform` the page's style gives it.
    pub transform: String,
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

    /// The declaration `name`, as the page wrote it.
    pub fn of(&self, name: &str) -> Option<String> {
        self.all
            .iter()
            .find(|(declared, _)| *declared == name)
            .map(|(_, value)| value.clone())
    }
}

/// The part of what a field holds that a value typed at the cursor took, and
/// how many units of the field's own text stand around it: what the field
/// held `before` and holds `after`, without the start and the end the two
/// share.
///
/// The text around the value is the field's, not the value's, so the verdict
/// is said of the part alone, and a limit the field declares leaves the value
/// only the room that text did not take. A page that changed its own text
/// too, as a field kept in upper case does, leaves a part wider than the
/// value, and the verdict says it changed.
pub fn inserted<'a>(before: &[u16], after: &'a [u16]) -> (&'a [u16], usize) {
    let start = before
        .iter()
        .zip(after)
        .take_while(|(old, new)| old == new)
        .count();
    let end = before[start..]
        .iter()
        .rev()
        .zip(after[start..].iter().rev())
        .take_while(|(old, new)| old == new)
        .count();
    (&after[start..after.len() - end], start + end)
}

/// What the field kept of the value `sent`, by the core's comparer: the part
/// the value took ([`inserted`]) where it went in at the cursor, against the
/// room the field's limit left it. `None` for a field that is never read.
pub fn judged(sent: &str, typed: &Typed) -> Option<Kept> {
    let held = typed.held.as_deref()?;
    let (part, around) = typed
        .before
        .as_deref()
        .map_or((held, 0), |before| inserted(before, held));
    let limit = typed
        .declared
        .max_length
        .and_then(|limit| usize::try_from(limit).ok())
        .map(|limit| limit.saturating_sub(around));
    let sent: Vec<u16> = sent.encode_utf16().collect();
    Some(kept(&items_of_utf16(&sent), &items_of_utf16(part), limit))
}

/// One typing into `field` the way a press types, and what came of it, as
/// JSON text: the field adapter as a press runs it, without the pack, for the
/// tests on pages.
///
/// `refused` with its `detail` where nothing takes typing, and otherwise
/// `kind`, `set`, `heard`, `declared` (each declaration by its name in HTML),
/// `failed`, `message`, `about` - the field's `tag`, `label`, `id`, `name`
/// and `transform` - `said` - what the page says of the field as the value
/// went in ([`said_json`]) - and `judged` - [`verdict_json`], or the verdict
/// `unread` for a field that is never read.
pub fn tried(field: &dyn Field, text: &str, way: Way) -> String {
    if let Err(refusal) = field.focus() {
        let (word, detail) = word_of(&refusal);
        return Object::new()
            .text("refused", word)
            .text("detail", &detail)
            .close();
    }
    let typed = field.type_text(text, way);
    let judged = judged(text, &typed).map_or_else(
        || Object::new().text("verdict", "unread").close(),
        verdict_json,
    );
    let declared = typed
        .declared
        .all
        .iter()
        .fold(Object::new(), |object, (name, value)| {
            object.text(name, value)
        })
        .close();
    let failed: Vec<String> = typed
        .failed
        .iter()
        .map(|check| check.name().to_owned())
        .collect();
    Object::new()
        .text("kind", &typed.kind)
        .flag("set", typed.set)
        .flag("heard", typed.heard)
        .raw("declared", &declared)
        .raw("failed", &texts(&failed))
        .text("message", &typed.message)
        .raw("about", &about_json(&typed.about))
        .raw("said", &said_json(&typed.said))
        .raw("judged", &judged)
        .close()
}

/// What names a field, as JSON text.
fn about_json(about: &About) -> String {
    Object::new()
        .text("tag", &about.tag)
        .text("label", &about.label)
        .text("id", &about.id)
        .text("name", &about.name)
        .text("transform", &about.transform)
        .close()
}

/// A verdict as JSON text: always `verdict`, a word of [`verdict_word`], and
/// for a cut also `kept` and `sent`, each with `graphemes`, `code_points`,
/// `utf16_units` and `bytes`, and `inside_grapheme` and `splits_pair`.
pub fn verdict_json(found: Kept) -> String {
    let object = Object::new().text("verdict", verdict_word(found));
    match found {
        Kept::CutAtLimit(cut) | Kept::Cut(cut) => object
            .raw("kept", &sizes_json(cut.kept))
            .raw("sent", &sizes_json(cut.sent))
            .flag("inside_grapheme", cut.inside_grapheme)
            .flag("splits_pair", cut.splits_pair),
        _ => object,
    }
    .close()
}

/// The word of a verdict. The rungs the comparer shares with `nkb tool
/// compare` carry its words, so a tester who uses both reads one word for one
/// thing.
const fn verdict_word(kept: Kept) -> &'static str {
    match kept {
        Kept::Identical => "identical",
        Kept::CutAtLimit(_) => "cut-at-limit",
        Kept::SameAfterNfc => "same-after-nfc",
        Kept::SameAfterNfkc => "same-after-nfkc",
        Kept::WhiteSpaceAtEnds => "white-space-at-ends",
        Kept::Invisible => "invisible-characters",
        Kept::LineBreaksAsSpaces => "line-breaks-as-spaces",
        Kept::Empty => "empty",
        Kept::Cut(_) => "cut",
        Kept::Different => "different",
    }
}

fn sizes_json(sizes: Sizes) -> String {
    Object::new()
        .number("graphemes", sizes.graphemes)
        .number("code_points", sizes.code_points)
        .number("utf16_units", sizes.utf16_units)
        .number("bytes", sizes.bytes)
        .close()
}

/// The word and the detail a script names a refusal with: what [`refusal_of`]
/// reads back.
pub fn word_of(refusal: &FieldRefusal) -> (&'static str, String) {
    match refusal {
        FieldRefusal::NoField => ("no-field", String::new()),
        FieldRefusal::NotText { kind } => ("not-text", kind.clone()),
        FieldRefusal::Disabled => ("disabled", String::new()),
        FieldRefusal::ReadOnly => ("read-only", String::new()),
        FieldRefusal::OtherOriginFrame { origin } => ("other-origin-frame", origin.clone()),
        FieldRefusal::NoAccess => ("no-access", String::new()),
        FieldRefusal::NotGranted => ("not-granted", String::new()),
        FieldRefusal::Module { detail } => ("module", detail.clone()),
        FieldRefusal::NoTab => ("no-tab", String::new()),
        FieldRefusal::PageSilent => ("page-silent", String::new()),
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
        "page-silent" => FieldRefusal::PageSilent,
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

    /// What the field held before `put` typed at the cursor, as UTF-16 code
    /// units - nothing after a `put` that replaced it all, and for a password
    /// field.
    #[wasm_bindgen(method)]
    fn held_before(this: &PageField) -> Option<Vec<u16>>;

    /// The value of the attribute `name` of [`DECLARATIONS`], or nothing.
    #[wasm_bindgen(method)]
    fn declared(this: &PageField, name: &str) -> Option<String>;

    /// The names of the browser's checks that fail, apart by spaces.
    #[wasm_bindgen(method)]
    fn failed(this: &PageField) -> String;

    /// What the browser says of a failed check.
    #[wasm_bindgen(method)]
    fn message(this: &PageField) -> String;

    /// The element's name in HTML.
    #[wasm_bindgen(method)]
    fn tag(this: &PageField) -> String;

    /// The field's label, as [`About::label`] says.
    #[wasm_bindgen(method)]
    fn label(this: &PageField) -> String;

    /// The field's `id` attribute, empty where it has none.
    #[wasm_bindgen(method)]
    fn id(this: &PageField) -> String;

    /// The field's `name` attribute, empty where it has none.
    #[wasm_bindgen(method)]
    fn name(this: &PageField) -> String;

    /// The `text-transform` of the field's style.
    #[wasm_bindgen(method)]
    fn transform(this: &PageField) -> String;

    /// What the page says of the field now, read through the object it
    /// gives.
    #[wasm_bindgen(method)]
    fn answer(this: &PageField) -> PageAnswer;
}

impl PageField {
    fn about(&self) -> About {
        About {
            tag: self.tag(),
            label: self.label(),
            id: self.id(),
            name: self.name(),
            transform: self.transform(),
        }
    }

    fn failing(&self) -> Vec<Check> {
        self.failed()
            .split_whitespace()
            .filter_map(Check::from_name)
            .collect()
    }
}

impl Revisited for PageField {
    fn read_again(&self, after: u32) -> Option<ReadAgain> {
        self.find().is_empty().then(|| ReadAgain {
            held: self.held(),
            failed: self.failing(),
            message: self.message(),
            said: crate::answer::read(&self.answer(), Some(after)),
        })
    }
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
        // The field as the tester found it, before the value goes in.
        let about = self.about();
        let heard = self.put(text, way == Way::Replace);
        Typed {
            kind: self.kind(),
            set: self.was_set(),
            heard,
            held: self.held(),
            before: match way {
                Way::Replace => None,
                Way::Insert => self.held_before(),
            },
            declared: Declared::from(|name| self.declared(name)),
            failed: self.failing(),
            message: self.message(),
            about,
            // Read last: a page that checks the value as it arrives has
            // answered by now.
            said: crate::answer::read(&self.answer(), None),
            no_answer: false,
        }
    }
}

/// The kinds of field the length a page declares binds: `maxlength` and
/// `minlength` count in these and nowhere else (HTML Standard, the attributes'
/// "applies to" lists, read 2026-12-08). A number field takes its `max` as a
/// number, not as a length.
const LENGTH_KINDS: [&str; 7] = [
    "text", "search", "url", "tel", "email", "password", "textarea",
];

/// The step of a number field that declares none (HTML Standard, "step
/// default", read 2026-12-23): it takes whole numbers alone.
const DEFAULT_STEP: &str = "1";

/// The rule the field with the focus declares, read without typing anything
/// and without reading what it holds: only its kind and the attributes that
/// bind that kind. Read when the tester presses the shortcut of "Find a value"
/// in the page, so the row of a generator can offer that rule (`D209`). `None`
/// where nothing takes typing there.
pub fn declared_rule(field: &PageField) -> Option<FieldRule> {
    if !field.find().is_empty() {
        return None;
    }
    rule_of(&field.kind(), |name| field.declared(name))
}

/// The rule a field of `kind` declares, by the attributes `declared` gives as
/// the page wrote them. `None` for a kind that has none, a field that declares
/// no bound, and one whose bounds make no rule this extension makes values for -
/// more than the largest, the least above the most, a number with an
/// exponent - so the row offers nothing rather than something the field did
/// not say.
pub fn rule_of(kind: &str, declared: impl Fn(&str) -> Option<String>) -> Option<FieldRule> {
    let word = |name: &str| declared(name).unwrap_or_default();
    match kind {
        "number" => {
            let step = match word("step").as_str() {
                "" => Decimal::parse(DEFAULT_STEP).ok(),
                "any" => None,
                step => Some(number(step)?),
            };
            let (least, most) = (bound(&word("min"), number)?, bound(&word("max"), number)?);
            // HTML writes a number with a dot whatever language the page is in.
            NumberRange::new(least, most, step, Separator::Dot)
                .ok()
                .map(FieldRule::Number)
        }
        "date" => {
            let (first, last) = (
                bound(&word("min"), parse_day)?,
                bound(&word("max"), parse_day)?,
            );
            // HTML writes a day this way whatever the browser shows.
            DateRange::new(first, last, DateNotation::Iso)
                .ok()
                .map(FieldRule::Date)
        }
        kind if LENGTH_KINDS.contains(&kind) => {
            // Both attributes count UTF-16 code units.
            let (least, most) = (
                bound(&word("minlength"), whole)?,
                bound(&word("maxlength"), whole)?,
            );
            let limit = Limit::new(Unit::Utf16, least, most).ok()?;
            Some(FieldRule::Length(of_kind(limit, kind)))
        }
        _ => None,
    }
}

/// The limit of a field that takes addresses alone, with the addresses it
/// takes as its content - or plain text where the limit leaves no room for the
/// shortest address, which is still a limit worth testing.
fn of_kind(limit: Limit, kind: &str) -> Limit {
    let content = match kind {
        "email" => Content::Email,
        "url" => Content::Url,
        _ => Content::Text,
    };
    limit.of_content(content).unwrap_or(limit)
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    /// The rule of a field of `kind` whose page wrote these attributes.
    fn declares(kind: &str, attributes: &[(&str, &str)]) -> Option<FieldRule> {
        rule_of(kind, |name| {
            attributes
                .iter()
                .find(|(written, _)| *written == name)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    #[test]
    fn a_field_declares_a_length_limit_in_utf16_units_only_where_the_length_binds() {
        let limit = |least, most, content| {
            let limit = Limit::new(Unit::Utf16, least, most).expect("a limit");
            Some(FieldRule::Length(
                limit.of_content(content).expect("a limit"),
            ))
        };
        for (kind, attributes, wanted) in [
            (
                "text",
                &[("maxlength", "50")][..],
                limit(None, Some(50), Content::Text),
            ),
            (
                "textarea",
                &[("maxlength", "50"), ("minlength", "2")],
                limit(Some(2), Some(50), Content::Text),
            ),
            (
                "password",
                &[("maxlength", "8")],
                limit(None, Some(8), Content::Text),
            ),
            // A field of addresses refuses a text that is none, so its limit
            // is tested with addresses.
            (
                "email",
                &[("maxlength", "50")],
                limit(None, Some(50), Content::Email),
            ),
            (
                "url",
                &[("maxlength", "200")],
                limit(None, Some(200), Content::Url),
            ),
            // No address is that short.
            (
                "email",
                &[("maxlength", "3")],
                limit(None, Some(3), Content::Text),
            ),
            // Kinds a length does not bind.
            ("number", &[("maxlength", "5")], None),
            ("date", &[("maxlength", "5")], None),
            ("editable", &[("maxlength", "5")], None),
            // Nothing declared.
            ("text", &[], None),
            // No limit: zero, more than the largest, the least above the most.
            ("text", &[("maxlength", "0")], None),
            ("text", &[("maxlength", "100001")], None),
            ("text", &[("maxlength", "5"), ("minlength", "9")], None),
            // Not a number as the browser hands it.
            ("text", &[("maxlength", "+5")], None),
        ] {
            assert_eq!(declares(kind, attributes), wanted, "{kind} {attributes:?}");
        }
    }

    #[test]
    fn a_number_field_declares_its_range_with_the_step_html_gives_it() {
        let range = |least: &str, most: &str, step: &str| {
            let read = |word: &str| Decimal::parse(word).ok();
            NumberRange::new(read(least), read(most), read(step), Separator::Dot)
                .ok()
                .map(FieldRule::Number)
        };
        for (attributes, wanted) in [
            // No step of its own: whole numbers.
            (&[("min", "1"), ("max", "10")][..], range("1", "10", "1")),
            (
                &[("min", "0.01"), ("max", "999.99"), ("step", "0.01")],
                range("0.01", "999.99", "0.01"),
            ),
            (&[("min", "-5"), ("step", "any")], range("-5", "", "")),
            (&[("max", "120")], range("", "120", "1")),
            // No bound, the least above the most, a step that is no step, and
            // a number written with an exponent.
            (&[("step", "0.5")], None),
            (&[], None),
            (&[("min", "10"), ("max", "1")], None),
            (&[("max", "10"), ("step", "0")], None),
            (&[("max", "1e3")], None),
            (&[("min", "1,5")], None),
        ] {
            assert_eq!(declares("number", attributes), wanted, "{attributes:?}");
        }
        // The same words on a slider or a text field are no range to type.
        for kind in ["range", "text", "editable"] {
            assert_eq!(declares(kind, &[("min", "1"), ("max", "10")]), None);
        }
    }

    #[test]
    fn a_date_field_declares_its_range_of_days() {
        let range = |first: &str, last: &str| {
            DateRange::new(parse_day(first), parse_day(last), DateNotation::Iso)
                .ok()
                .map(FieldRule::Date)
        };
        for (attributes, wanted) in [
            (
                &[("min", "2026-01-01"), ("max", "2026-12-31")][..],
                range("2026-01-01", "2026-12-31"),
            ),
            (&[("max", "2026-12-31")], range("", "2026-12-31")),
            (&[], None),
            (&[("min", "2026-12-31"), ("max", "2026-01-01")], None),
            (&[("min", "2026-02-30")], None),
            (&[("min", "tomorrow"), ("max", "2026-12-31")], None),
        ] {
            assert_eq!(declares("date", attributes), wanted, "{attributes:?}");
        }
        // The kinds beside it name another thing by the same attributes.
        for kind in ["datetime-local", "month", "week", "time"] {
            assert_eq!(declares(kind, &[("min", "2026-01-01")]), None, "{kind}");
        }
    }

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
            ("page-silent", FieldRefusal::PageSilent),
            ("no-field", FieldRefusal::NoField),
            ("something-new", FieldRefusal::NoField),
        ] {
            assert_eq!(refusal_of(word, ""), refusal, "{word}");
        }
    }

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn every_refusal_reads_back_as_itself_from_its_word() {
        for refusal in [
            FieldRefusal::NoField,
            FieldRefusal::NotText {
                kind: "checkbox".to_owned(),
            },
            FieldRefusal::Disabled,
            FieldRefusal::ReadOnly,
            FieldRefusal::OtherOriginFrame {
                origin: "https://pay.example".to_owned(),
            },
            FieldRefusal::NoAccess,
            FieldRefusal::NotGranted,
            FieldRefusal::Module {
                detail: "no memory".to_owned(),
            },
            FieldRefusal::NoTab,
            FieldRefusal::PageSilent,
        ] {
            let (word, detail) = word_of(&refusal);
            assert_eq!(refusal_of(word, &detail), refusal);
        }
    }

    fn verdict_of(sent: &str, held: &str, limit: Option<usize>) -> String {
        verdict_json(kept(
            &items_of_utf16(&units(sent)),
            &items_of_utf16(&units(held)),
            limit,
        ))
    }

    #[test]
    fn every_verdict_has_its_own_word() {
        let words: Vec<String> = [
            ("abc", "abc", None),
            ("abcdef", "abc", Some(3)),
            ("cafe\u{301}", "caf\u{E9}", None),
            ("\u{FB01}le", "file", None),
            (" abc", "abc", None),
            ("a\u{200B}b", "ab", None),
            ("one\ntwo", "one two", None),
            ("abc", "", None),
            ("abcdef", "abc", None),
            ("abc", "abd", None),
        ]
        .into_iter()
        .map(|(sent, held, limit)| verdict_of(sent, held, limit))
        .map(|json| {
            let start = json.find(r#""verdict":""#).expect("a verdict") + 11;
            json.get(start..)
                .and_then(|rest| rest.split('"').next())
                .expect("a word")
                .to_owned()
        })
        .collect();
        assert_eq!(
            words,
            [
                "identical",
                "cut-at-limit",
                "same-after-nfc",
                "same-after-nfkc",
                "white-space-at-ends",
                "invisible-characters",
                "line-breaks-as-spaces",
                "empty",
                "cut",
                "different",
            ]
        );
    }

    #[test]
    fn a_cut_says_how_much_of_the_value_the_field_kept() {
        assert_eq!(
            verdict_of("Kowalski ", "Kowalski", Some(8)),
            concat!(
                r#"{"verdict":"cut-at-limit","#,
                r#""kept":{"graphemes":8,"code_points":8,"utf16_units":8,"bytes":8},"#,
                r#""sent":{"graphemes":9,"code_points":9,"utf16_units":9,"bytes":9},"#,
                r#""inside_grapheme":false,"splits_pair":false}"#,
            )
        );
        assert_eq!(
            verdict_of("abc", "abc", Some(3)),
            r#"{"verdict":"identical"}"#
        );
    }

    #[test]
    fn the_first_unit_of_a_pair_arrives_as_itself() {
        // What a page's `slice(0, 3)` leaves of "ab" and an emoji.
        let found = verdict_json(kept(
            &items_of_utf16(&units("ab\u{1F600}")),
            &items_of_utf16(&[0x61, 0x62, 0xD83D]),
            Some(3),
        ));
        assert!(found.contains(r#""splits_pair":true"#), "{found}");
        assert!(found.contains(r#""utf16_units":3"#), "{found}");
    }

    #[test]
    fn the_part_a_value_took_is_what_the_field_gained_between_its_own_text() {
        for (before, after, part, around) in [
            ("ab", "aXYb", "XY", 2),
            ("", "XY", "XY", 0),
            ("ab", "abXY", "XY", 2),
            ("ab", "XYab", "XY", 2),
            // Typed over a selection: the selected text is gone, and the
            // part is what took its place.
            ("a--b", "aXYb", "XY", 2),
            // A page that drops the value keeps its own text and nothing else.
            ("12", "12", "", 2),
            // A value made of the field's own letters is told apart all the
            // same: only its length can be.
            ("aa", "aaa", "a", 2),
            // A page that changed its own text as well: the part is wider
            // than the value.
            ("ab", "AXYB", "AXYB", 0),
        ] {
            let after = units(after);
            let (found, beside) = inserted(&units(before), &after);
            assert_eq!(
                (String::from_utf16_lossy(found), beside),
                (part.to_owned(), around),
                "{before} -> {}",
                String::from_utf16_lossy(&after)
            );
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
