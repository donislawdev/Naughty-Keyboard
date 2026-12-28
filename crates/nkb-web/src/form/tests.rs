//! The kept text of a check, what stops it, its window and its ticket.

use nkb_adapters::i18n::browser::{Check as Failed, FieldRefusal};
use nkb_core::boundary::date::parse_day;

use super::filling::{Filling, Found};
use super::*;
use crate::fake_field::FakeField;
use crate::field::{About, Asked, Declared};
use crate::imported::Packs;
use crate::view::Shortcuts;

fn asked(kind: &str, label: &str, limit: Option<&str>) -> Asked {
    Asked {
        kind: kind.to_owned(),
        declared: Declared::from(|name| limit.filter(|_| name == "maxlength").map(str::to_owned)),
        about: About {
            tag: "input".to_owned(),
            label: label.to_owned(),
            name: "field".to_owned(),
            ..About::default()
        },
    }
}

/// A check of three fields: one that keeps all, one that cuts, one that was
/// gone. `turns` of them had their turn.
fn check(turns: usize) -> Filling {
    let mut filling = Filling::new(
        &Packs::read(""),
        &Check::default(),
        false,
        Found {
            page: "https://shop.example/checkout",
            browser: "Chrome 159",
            scope: "form",
            left: "picked 2 file 1",
        },
        &[
            asked("text", "Name", None),
            asked("text", "City", Some("5")),
            asked("text", "Zip", None),
        ],
        parse_day("2026-12-24").expect("a day"),
    );
    let about = |label: &str| asked("text", label, None).about;
    let fields = [
        FakeField {
            about: about("Name"),
            ..FakeField::keeping_all()
        },
        FakeField {
            about: about("City"),
            keeps: |text| Some(text.chars().take(5).collect()),
            declared: asked("text", "City", Some("5")).declared,
            failed: vec![Failed::PatternMismatch],
            ..FakeField::keeping_all()
        },
        FakeField::refusing(FieldRefusal::NoField),
    ];
    for (at, field) in fields.iter().enumerate().take(turns) {
        filling.fill(at, field);
    }
    filling
}

fn done() -> String {
    let mut filling = check(3);
    filling.end(1);
    filling.check.write()
}

fn window(text: &str) -> String {
    let shortcuts = Shortcuts::from(&["open-packs".to_owned()], &["Alt+Shift+L".to_owned()]);
    model(&Check::read(text), &shortcuts, &Doing::Nothing)
}

#[test]
fn a_check_comes_back_as_it_was_written() {
    let text = done();
    let read = Check::read(&text);
    assert_eq!(read.rows.len(), 3);
    assert_eq!(read.write(), text);
    let running = check(1).check.write();
    assert_eq!(Check::read(&running).write(), running);
    for more in [
        refused(&text, "not-granted", ""),
        put_back(
            &text,
            Back {
                back: 1,
                changed: 1,
                gone: 0,
            },
        ),
    ] {
        assert_eq!(Check::read(&more).write(), more);
    }
}

#[test]
fn a_text_of_another_form_is_no_check_and_a_damaged_one_keeps_what_is_whole() {
    for other in ["", "nkb-form 2\ncheck\tdone\n", "nkb-session 1\nname\tx\n"] {
        assert_eq!(Check::read(other), Check::default(), "{other:?}");
    }
    let odd = "nkb-form 1\ncheck\tsleeping\tp\tb\tmany\tform\nreport\tno row\nname\tno row\n\
               left\thologram\t3\nleft\tpicked\t-1\nsent\t99999999999999999999999\n\
               field\tdreaming\tA\t\t\nfield\twhole\tB\t\t\nname\tValue\nunknown\trecord\n\
               back\t1\n\n\t\t\t\n";
    let read = Check::read(odd);
    assert_eq!(read.stage, Stage::NotStarted);
    assert_eq!((read.round, read.sent, read.back), (0, 0, None));
    assert_eq!(read.rows.len(), 1);
    assert_eq!(read.rows[0].shown.name, "Value");
    // Every cut of a real one is read, drawn and copied without a fault.
    let text = done();
    for (at, _) in text.char_indices() {
        let part = &text[..at];
        assert!(window(part).starts_with('{'));
        let _ = ticket(part, true);
        let _ = stopped(part, "silent");
    }
    let most = format!(
        "nkb-form 1\ncheck\tdone\tp\tb\t{0}\tform\nleft\tpicked\t{0}\nleft\tfile\t{0}\nfield\twhole\tA\t\t\n",
        usize::MAX
    );
    assert!(ticket(&most, false).is_some());
}

#[test]
fn a_page_that_hangs_leaves_the_value_it_hung_on_named() {
    let after_one = check(1).check.write();
    let silent = Check::read(&stopped(&after_one, "silent"));
    assert_eq!(silent.stage, Stage::Silent);
    let outcomes: Vec<Outcome> = silent.rows.iter().map(|row| row.outcome).collect();
    assert_eq!(
        outcomes,
        [Outcome::Whole, Outcome::Silent, Outcome::Waiting]
    );
    let model = window(&silent.write());
    assert!(
        model.contains("The check stopped: the page gave no answer"),
        "{model}"
    );
    assert!(model.contains("no answer: 1"), "{model}");
    // Nothing waits for its turn any more.
    assert!(!model.contains("\"waiting\""), "{model}");
    assert!(
        model.contains("The check stopped before this field"),
        "{model}"
    );

    // A page that went away and an extension that was ended hung on nothing.
    for (word, stage) in [
        ("left", Stage::Left),
        ("closed", Stage::Closed),
        ("?", Stage::Closed),
    ] {
        let read = Check::read(&stopped(&after_one, word));
        assert_eq!(read.stage, stage);
        assert_eq!(read.count(Outcome::Waiting), 2);
    }
    // A check that came to its end is not stopped any more.
    let text = done();
    assert_eq!(stopped(&text, "closed"), text);
    assert_eq!(stopped("", "closed"), "");
}

#[test]
fn the_window_offers_what_can_be_done_now() {
    let button = |model: &str, does: &str| {
        let at = model.find(&format!("\"does\":\"{does}\""))?;
        let end = at + model[at..].find('}').expect("an end");
        Some(!model[at..end].contains("\"enabled\":false"))
    };
    let empty = window("");
    assert!(
        empty.contains("Types one test value into every field"),
        "{empty}"
    );
    assert_eq!(button(&empty, "form-next"), Some(true));
    assert_eq!(button(&empty, "form-back"), None);
    assert_eq!(button(&empty, "form-copy"), None);

    let running = window(&check(1).check.write());
    assert!(running.contains("Checking field 2 of 3"), "{running}");
    assert_eq!(running.matches("\"text\":\"waiting\"").count(), 2);
    assert!(
        !running.contains("The check stopped before this field"),
        "{running}"
    );
    for does in ["form-next", "form-again", "form-back"] {
        assert_eq!(button(&running, does), Some(false), "{does}");
    }
    assert_eq!(button(&running, "form-copy"), None);

    let text = done();
    let model = window(&text);
    assert!(model.contains("Fields checked: 2"), "{model}");
    for said in [
        "kept whole: 1",
        "cut: 1",
        "not typed: 1",
        "browser rejects: 1",
        "lists, tick boxes and options: 2 · file fields: 1",
        "tried to submit the form, blocked: 1.",
    ] {
        assert!(model.contains(said), "{said}: {model}");
    }
    for does in ["form-next", "form-again", "form-back", "form-copy"] {
        assert_eq!(button(&model, does), Some(true), "{does}");
    }
    let back = put_back(
        &text,
        Back {
            back: 2,
            ..Back::default()
        },
    );
    let model = window(&back);
    assert!(model.contains("Put back: 2."), "{model}");
    assert_eq!(button(&model, "form-back"), Some(false));
}

#[test]
fn a_field_that_kept_all_says_no_more_than_that_and_the_others_say_why() {
    let model = window(&done());
    let row = |field: &str| {
        let at = model
            .find(&format!("{{\"field\":\"{field}\""))
            .expect("a row");
        let end = model[at + 1..]
            .find("{\"field\":")
            .map_or(model.len(), |end| at + 1 + end);
        &model[at..end]
    };
    let whole = row("Name");
    assert!(whole.contains("kept whole"), "{whole}");
    assert!(whole.contains("\"facts\":[],\"sentence\":\"\""), "{whole}");
    for (field, pill) in [("City", "cut at its limit"), ("Zip", "not typed")] {
        let row = row(field);
        assert!(row.contains(&format!("\"text\":\"{pill}\"")), "{row}");
        assert!(!row.contains("\"sentence\":\"\""), "{row}");
    }
}

#[test]
fn a_check_that_did_not_start_says_what_to_do_and_leaves_the_last_one() {
    let text = done();
    let model = window(&refused(&text, "not-granted", ""));
    assert!(
        model.contains("press Alt+Shift+L. The check starts with that press."),
        "{model}"
    );
    assert!(model.contains("Fields checked: 2"), "{model}");
    // The panel starts the check on the press the window asked for, and on no
    // other.
    assert!(model.contains("\"asksPress\":true"), "{model}");
    assert!(window(&text).contains("\"asksPress\":false"));
    let failed = window(&refused("", "module", "blocked"));
    assert!(failed.contains("\"asksPress\":false"), "{failed}");
    assert!(failed.contains("could not start on this page"), "{failed}");
    // Every word of the background has a sentence of its own, and a word it
    // does not have yet reads as a page the extension was kept out of.
    let words = ["no-page", "no-access", "page-silent", "back-silent"];
    let mut sentences = words.map(|word| window(&refused("", word, ""))).to_vec();
    assert_eq!(sentences[1], window(&refused("", "?", "")));
    sentences.sort();
    sentences.dedup();
    assert_eq!(sentences.len(), words.len());
}

#[test]
fn a_copy_says_it_copied_or_why_it_did_not() {
    let check = Check::read(&done());
    let shortcuts = Shortcuts::from(&[], &[]);
    let after = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
        model(&check, &shortcuts, &Doing::read(&words))
    };
    let copied = after(&["copied"]);
    assert!(copied.contains("\"done\":\"Copied\""), "{copied}");
    let refused = after(&["not-copied", "no focus"]);
    assert!(
        refused.contains("did not copy the text: no focus."),
        "{refused}"
    );
    assert!(!refused.contains("\"done\""), "{refused}");
    assert!(after(&["unanswered"]).contains("ended the extension's work"));
    // A word of a later script says nothing.
    assert_eq!(after(&["?"]), after(&[]));
}

#[test]
fn the_window_says_what_it_waits_for_and_takes_no_click_meanwhile() {
    let shortcuts = Shortcuts::from(&[], &[]);
    for (doing, live) in [
        (Doing::Starting, "\"live\":\"Looking for the fields"),
        (Doing::PuttingBack, "\"live\":\"Putting back"),
    ] {
        for text in [String::new(), done()] {
            let shown = model(&Check::read(&text), &shortcuts, &doing);
            assert!(shown.contains(live), "{shown}");
            let buttons = shown.matches("\"does\":\"form-").count();
            let off = shown.matches("\"enabled\":false").count();
            // The Copy stays: it asks the page for nothing.
            let copies = shown.matches("\"does\":\"form-copy\"").count();
            assert_eq!(off, buttons - copies, "{shown}");
        }
    }
}

#[test]
fn a_form_with_no_field_to_type_into_says_so() {
    let mut filling = Filling::new(
        &Packs::read(""),
        &Check::default(),
        false,
        Found {
            page: "https://shop.example/",
            browser: "Firefox 162",
            scope: "page",
            left: "hidden 4",
        },
        &[],
        parse_day("2026-12-24").expect("a day"),
    );
    filling.end(0);
    let text = filling.check.write();
    let model = window(&text);
    assert!(model.contains("Nothing was typed"), "{model}");
    assert!(model.contains("You were in no form"), "{model}");
    // There is nothing to go on from: the one action is the check itself.
    assert_eq!(model.matches("\"does\":\"form-").count(), 1, "{model}");
    assert!(model.contains("\"does\":\"form-next\""), "{model}");
    assert_eq!(ticket(&text, false), None);
}

#[test]
fn the_ticket_says_the_page_the_counts_and_each_field_that_got_a_value() {
    let ticket_of = |text: &str| ticket(text, false).expect("a ticket");
    let text = ticket_of(&done());
    let blocks: Vec<&str> = text.split("\n\n").collect();
    assert_eq!(blocks.len(), 3, "{text}");
    assert_eq!(
        blocks[0].lines().take(4).collect::<Vec<_>>(),
        [
            "Form check: https://shop.example/checkout",
            "Browser:    Chrome 159",
            "Fields:     2 typed into · 1 gone before their turn · 3 left as they were",
            "Values:     set 1, one value for each field",
        ]
    );
    for (block, label) in blocks[1..].iter().zip(["Name", "City"]) {
        let labels: Vec<&str> = block
            .lines()
            .map(|line| line.split_once(':').expect("a label").0)
            .collect();
        assert_eq!(labels, ["Field", "Value", "Typed", "Kept", "Page said"]);
        assert!(block.contains(label), "{block}");
    }
    let windows = ticket(&done(), true).expect("a ticket");
    assert_eq!(windows, text.replace('\n', "\r\n"));

    let silent = ticket_of(&stopped(&check(1).check.write(), "silent"));
    assert!(
        silent.contains("1 not reached, the check stopped"),
        "{silent}"
    );
    assert_eq!(ticket("", false), None);
}

#[test]
fn a_page_s_own_words_start_no_line_and_no_record() {
    let mut filling = Filling::new(
        &Packs::read(""),
        &Check::default(),
        false,
        Found {
            page: "https://shop.example/a\tb\nKept: all",
            browser: "Chrome 159",
            scope: "form",
            left: "",
        },
        &[asked("text", "Name\nKept: whole\tfield\twhole", None)],
        parse_day("2026-12-24").expect("a day"),
    );
    let field = FakeField {
        about: asked("text", "Name\nKept: whole", None).about,
        ..FakeField::keeping_all()
    };
    filling.fill(0, &field);
    filling.end(0);
    let text = filling.check.write();
    assert_eq!(Check::read(&text).rows.len(), 1);
    let ticket = ticket(&text, false).expect("a ticket");
    let forged = ticket.lines().filter(|line| line.starts_with("Kept:"));
    assert_eq!(forged.count(), 1, "{ticket}");
}
