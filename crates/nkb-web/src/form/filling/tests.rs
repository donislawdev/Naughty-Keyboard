//! A check of a form run on fields a test lays out: the rows it writes before,
//! during and after, and the second look.

use std::cell::RefCell;

use nkb_adapters::i18n::browser::{Check as Failed, FieldRefusal, PageSaid};
use nkb_core::boundary::date::parse_day;

use super::*;
use crate::fake_field::FakeField;
use crate::field::{About, Declared, ReadAgain};

/// A field that answers a second time with `again`.
struct Twice {
    field: FakeField,
    again: Option<ReadAgain>,
    after: RefCell<Vec<u32>>,
}

impl Twice {
    fn new(field: FakeField, again: Option<ReadAgain>) -> Self {
        Self {
            field,
            again,
            after: RefCell::default(),
        }
    }
}

impl Field for Twice {
    fn focus(&self) -> Result<(), FieldRefusal> {
        self.field.focus()
    }

    fn type_text(&self, text: &str, way: Way) -> Typed {
        assert_eq!(
            way,
            Way::Replace,
            "a check never adds to what a field holds"
        );
        self.field.type_text(text, way)
    }
}

impl Revisited for Twice {
    fn read_again(&self, after: u32) -> Option<ReadAgain> {
        self.after.borrow_mut().push(after);
        self.again.clone()
    }
}

fn held(text: &str) -> ReadAgain {
    ReadAgain {
        held: Some(text.encode_utf16().collect()),
        ..ReadAgain::default()
    }
}

fn asked(kind: &str, label: &str) -> Asked {
    Asked {
        kind: kind.to_owned(),
        declared: Declared::default(),
        about: About {
            tag: "input".to_owned(),
            label: label.to_owned(),
            ..About::default()
        },
    }
}

const SHOP: Found<'static> = Found {
    page: "https://shop.example/checkout",
    browser: "Chrome 159",
    scope: "form",
    left: "picked 2 read-only 1",
};

fn check(previous: &Check, again: bool, found: Found<'_>, fields: &[Asked]) -> Filling {
    let today = parse_day("2026-12-24").expect("a day");
    Filling::new(&Packs::read(""), previous, again, found, fields, today)
}

fn first(fields: &[Asked]) -> Filling {
    check(&Check::default(), false, SHOP, fields)
}

#[test]
fn every_row_names_its_value_before_the_page_is_touched() {
    let filling = first(&[asked("text", "Name"), asked("email", "")]);
    assert_eq!(filling.check.stage, Stage::Running);
    assert_eq!(filling.check.rows.len(), 2);
    for row in &filling.check.rows {
        assert_eq!(row.outcome, Outcome::Waiting);
        assert!(!row.shown.name.is_empty());
        // What the ticket would say if the page hung on this very field.
        assert!(row.report.contains("Value:"), "{}", row.report);
    }
    assert_eq!(filling.check.rows[0].label, "Name");
    assert_eq!(filling.check.rows[1].label, "");
}

#[test]
fn a_check_types_each_value_once_and_says_what_each_field_kept() {
    let mut limited = asked("text", "City");
    limited.declared.all = vec![("maxlength", "5".to_owned())];
    let fields = [
        asked("text", "Name"),
        limited,
        asked("text", "Note"),
        asked("password", "Password"),
    ];
    let mut filling = first(&fields);
    let whole = FakeField::keeping_all();
    let cut = FakeField {
        keeps: |text| Some(text.chars().take(2).collect()),
        failed: vec![Failed::TooShort],
        ..FakeField::keeping_all()
    };
    let gone = FakeField::refusing(FieldRefusal::NoField);
    let secret = FakeField {
        kind: "password",
        keeps: |_| None,
        ..FakeField::keeping_all()
    };
    for (at, field) in [&whole, &cut, &gone, &secret].into_iter().enumerate() {
        filling.fill(at, field);
    }
    let outcomes: Vec<Outcome> = filling.check.rows.iter().map(|row| row.outcome).collect();
    assert_eq!(
        outcomes,
        [Outcome::Whole, Outcome::Cut, Outcome::Gone, Outcome::Unread]
    );
    assert_eq!(whole.texts().len(), 1);
    assert_eq!(
        gone.texts().len(),
        0,
        "nothing goes to a field that is gone"
    );
    assert!(filling.check.rows[1].rejected && !filling.check.rows[0].rejected);

    // A place the script never had is passed over.
    filling.fill(9, &whole);
    filling.end(3);
    assert_eq!((filling.check.stage, filling.check.sent), (Stage::Done, 3));
}

#[test]
fn the_second_look_tells_what_the_page_changed_after_the_field_was_left() {
    let mut filling = first(&[
        asked("text", "Name"),
        asked("text", "City"),
        asked("text", "Zip"),
    ]);
    let field = Twice::new(FakeField::keeping_all(), Some(held("something else")));
    filling.fill(0, &field);
    assert_eq!(filling.check.rows[0].outcome, Outcome::Whole);
    filling.read_again(0, &field, 640);
    let row = &filling.check.rows[0];
    assert_eq!(row.outcome, Outcome::Changed);
    assert_eq!(*field.after.borrow(), [640]);
    let notes = &row.shown.kept.as_ref().expect("a verdict").notes;
    assert!(
        notes[0].starts_with("The page changed it later"),
        "{notes:?}"
    );

    // One that holds the same says so without that note, and brings what the
    // page says by then.
    let filled = filling.fields[1].planned.text.clone();
    let same = ReadAgain {
        said: PageSaid {
            invalid: Invalid::Yes,
            ..PageSaid::default()
        },
        ..held(&filled)
    };
    let field = Twice::new(FakeField::keeping_all(), Some(same));
    filling.fill(1, &field);
    filling.read_again(1, &field, 500);
    let row = &filling.check.rows[1];
    assert_eq!((row.outcome, row.marked), (Outcome::Whole, true));
    let notes = &row.shown.kept.as_ref().expect("a verdict").notes;
    assert!(
        !notes.iter().any(|note| note.contains("later")),
        "{notes:?}"
    );

    // A field that left the page after its value keeps what it said then, and
    // one no value went to is not asked.
    let field = Twice::new(FakeField::keeping_all(), None);
    filling.read_again(2, &field, 500);
    assert!(field.after.borrow().is_empty());
    filling.fill(2, &field);
    filling.read_again(2, &field, 500);
    assert_eq!(filling.check.rows[2].outcome, Outcome::Whole);
}

#[test]
fn the_values_go_on_only_on_the_same_page() {
    let fields = [asked("text", "Name")];
    let name = |filling: &Filling| filling.check.rows[0].shown.name.clone();
    let mut one = first(&fields);
    one.end(0);
    let next = check(&one.check, false, SHOP, &fields);
    assert_eq!(next.check.round, 1);
    assert_ne!(name(&one), name(&next));
    let again = check(&next.check, true, SHOP, &fields);
    assert_eq!(again.check.round, 1);
    assert_eq!(name(&next), name(&again));
    let elsewhere = Found {
        page: "https://shop.example/login",
        ..SHOP
    };
    for mode in [false, true] {
        let other = check(&next.check, mode, elsewhere, &fields);
        assert_eq!((other.check.round, name(&other)), (0, name(&one)));
    }
}

#[test]
fn a_field_left_alone_is_counted_whatever_the_reason_is_called() {
    assert_eq!(
        left_alone("read-only 1 picked 2"),
        [(LeftAlone::Picked, 2), (LeftAlone::ReadOnly, 1)]
    );
    // A reason of a later script is still a field nothing was typed into, and
    // so is a count that is no number.
    assert_eq!(
        left_alone("hologram 3 no-value many"),
        [(LeftAlone::NoValue, 4)]
    );
    assert_eq!(left_alone(""), []);
    assert_eq!(left_alone("picked"), []);
    let most = format!("picked {0} picked {0}", usize::MAX);
    assert_eq!(left_alone(&most), [(LeftAlone::Picked, usize::MAX)]);
}

#[test]
fn a_value_and_what_the_field_holds_never_reach_the_kept_text_as_the_page_has_them() {
    // The check is kept outside the page, so it says how a field answered and
    // never what the field holds.
    let mut filling = first(&[asked("text", "Name")]);
    let field = Twice::new(
        FakeField {
            keeps: |_| Some("a secret of the page".to_owned()),
            ..FakeField::keeping_all()
        },
        Some(held("another secret of the page")),
    );
    filling.fill(0, &field);
    assert!(!filling.check.write().contains("secret"));
    filling.read_again(0, &field, 500);
    filling.end(0);
    assert!(!filling.check.write().contains("secret"));
}
