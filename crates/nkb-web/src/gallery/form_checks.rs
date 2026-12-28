//! The gallery's states of the window "Check the form": before a check, while
//! one runs, and what each kind of end leaves to read.

use nkb_adapters::i18n::browser::{Check as Failed, FieldRefusal, Invalid, PageSaid};

use super::states::state;
use super::{BROWSER, Browser, PAGE, State, TODAY};
use crate::fake_field::FakeField;
use crate::field::{About, Asked, Declared, ReadAgain};
use crate::form::{Check, Filling, Found};
use crate::imported::Packs;

/// A field of the form a state is drawn on, by the kind and the label the page
/// gives it and the attributes it declares.
fn field(kind: &'static str, label: &str, declared: &[(&str, &str)]) -> FakeField {
    FakeField {
        kind,
        declared: Declared::from(|name| {
            let (_, value) = declared.iter().find(|(declared, _)| *declared == name)?;
            Some((*value).to_owned())
        }),
        about: About {
            tag: "input".to_owned(),
            label: label.to_owned(),
            ..About::default()
        },
        ..FakeField::keeping_all()
    }
}

/// The fields of an order: one for each answer a field may give.
fn order() -> [FakeField; 8] {
    let kept = |text: &str| {
        Some(ReadAgain {
            held: Some(text.encode_utf16().collect()),
            ..ReadAgain::default()
        })
    };
    [
        field("text", "Full name", &[]),
        FakeField {
            keeps: |text| Some(text.chars().take(30).collect()),
            ..field("text", "City", &[("maxlength", "30")])
        },
        FakeField {
            failed: vec![Failed::TypeMismatch],
            message: "Please include an '@' in the email address.",
            said: PageSaid {
                invalid: Invalid::Yes,
                error: "Enter an e-mail address we can write to.".to_owned(),
                ..PageSaid::default()
            },
            ..field("email", "E-mail", &[("required", "")])
        },
        FakeField {
            again: kept("+48 600 000 000"),
            ..field("tel", "Phone", &[])
        },
        FakeField {
            keeps: |_| Some(String::new()),
            ..field("number", "", &[("min", "1"), ("max", "10")])
        },
        FakeField {
            keeps: |_| None,
            ..field("password", "Password", &[])
        },
        FakeField {
            refusal: Some(FieldRefusal::NoField),
            ..field("text", "Company", &[])
        },
        field("textarea", "Note for the courier", &[]),
    ]
}

/// A check of `fields` on the page `page`, `turns` of which had their turn.
fn check_of(page: &str, scope: &str, left: &str, fields: &[FakeField], turns: usize) -> Filling {
    let asked: Vec<Asked> = fields
        .iter()
        .map(|field| Asked {
            kind: field.kind.to_owned(),
            declared: field.declared.clone(),
            about: field.about.clone(),
        })
        .collect();
    let found = Found {
        page,
        browser: BROWSER,
        scope,
        left,
    };
    let mut made = Filling::new(
        &Packs::read(""),
        &Check::default(),
        false,
        found,
        &asked,
        crate::day(TODAY),
    );
    for (at, field) in fields.iter().enumerate().take(turns) {
        made.fill(at, field);
    }
    made
}

/// The same, come to its end: every field read again, and `sent` attempts of
/// the page to submit the form held back.
fn ended(page: &str, scope: &str, left: &str, fields: &[FakeField], sent: usize) -> String {
    let mut made = check_of(page, scope, left, fields, fields.len());
    for (at, field) in fields.iter().enumerate() {
        made.read_again(at, field, 500);
    }
    made.end(sent);
    made.check.write()
}

/// The window open over the panel on the check `check`, waiting for or saying
/// `doing`.
fn window(
    name: &'static str,
    browser: Browser,
    check: String,
    doing: &'static [&'static str],
    shows: &'static str,
) -> State {
    State {
        check: Some((check, doing)),
        ..state(name, browser, ("", ""), &[], shows)
    }
}

/// The window before a check and while one runs.
fn before_the_end(running: &str) -> [State; 4] {
    let (chrome, firefox) = (Browser::Chrome, Browser::Firefox);
    [
        window(
            "form-start",
            chrome,
            String::new(),
            &[],
            "Types one test value into every field",
        ),
        window(
            "form-starting",
            chrome,
            String::new(),
            &["starting"],
            "Looking for the fields",
        ),
        window(
            "form-not-granted",
            firefox,
            crate::form_refused("", "not-granted", ""),
            &[],
            "The check starts with that press",
        ),
        window(
            "form-running",
            chrome,
            running.to_owned(),
            &[],
            "Checking field 4 of 8",
        ),
    ]
}

/// Labels and an address longer than the panel is wide, some with no space to
/// break at.
fn long_texts() -> String {
    let fields = [
        field(
            "text",
            "The name of the person or of the company the invoice is made out to, as it stands in the register",
            &[],
        ),
        field("text", &"unbroken".repeat(20), &[]),
    ];
    let address = format!("https://shop.example/{}", "checkout-".repeat(20));
    ended(&address, "form", "", &fields, 0)
}

pub(super) fn form_checks() -> Vec<State> {
    let (chrome, firefox) = (Browser::Chrome, Browser::Firefox);
    let left = "picked 2 read-only 1 file 1";
    let running = check_of(PAGE, "form", left, &order(), 3).check.write();
    let done = ended(PAGE, "form", left, &order(), 1);
    let mut all = Vec::from(before_the_end(&running));
    all.extend([
        window(
            "form-done",
            chrome,
            done.clone(),
            &[],
            "page marks invalid: 1",
        ),
        window(
            "form-copied",
            chrome,
            done.clone(),
            &["copied"],
            "\"done\":\"Copied\"",
        ),
        window(
            "form-not-copied",
            firefox,
            done.clone(),
            &["not-copied", "Clipboard write was blocked"],
            "The browser did not copy the text",
        ),
        window(
            "form-put-back",
            firefox,
            crate::form_put_back(&done, 5, 1, 1),
            &[],
            "Password fields cannot be put back",
        ),
        window(
            "form-stopped",
            chrome,
            crate::form_stopped(&running, "silent"),
            &[],
            "The check stopped: the page gave no answer",
        ),
        window(
            "form-no-fields",
            firefox,
            ended(PAGE, "page", "picked 3 hidden 2", &[], 0),
            &[],
            "no field here takes a test value",
        ),
        window("form-long", chrome, long_texts(), &[], "unbrokenunbroken"),
    ]);
    all
}
