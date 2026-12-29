//! The page walked by its keys and clicks.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use proptest::prelude::*;

use super::*;
use crate::query::BACKSPACE;

fn press(text: &str) -> KeyPress<'_> {
    KeyPress {
        text,
        control: false,
        alt: false,
        meta: false,
    }
}

fn fill_in(page: &mut GeneratorsPage, field: usize, text: &str) {
    for letter in text.chars() {
        page.typed(field, press(letter.encode_utf8(&mut [0; 4])));
    }
}

fn search(page: &mut GeneratorsPage, text: &str) {
    for letter in text.chars() {
        page.press(press(letter.encode_utf8(&mut [0; 4])));
    }
}

fn next_ones(page: &GeneratorsPage) -> Vec<usize> {
    let made = page.made().into_iter().enumerate();
    made.filter(|(_, line)| line.next)
        .map(|(at, _)| at)
        .collect()
}

#[test]
fn it_opens_on_the_first_generator_and_says_what_to_type() {
    let page = GeneratorsPage::new(Now::default());
    assert_eq!(page.head().name, "Length limit");
    assert_eq!(page.fields().len(), 4, "two lines and two choices");
    assert!(page.made().is_empty());
    assert!(page.said().starts_with("Type the limit the field states."));
    assert_eq!((page.head().count.as_str(), page.aside()), ("", ""));
    assert_eq!(page.chosen(), None);
}

#[test]
fn a_limit_typed_gives_values_and_the_button_hands_them_on() {
    let mut page = GeneratorsPage::new(Now {
        keys: Some("Alt+Shift+N".to_owned()),
        ..Now::default()
    });
    fill_in(&mut page, 0, "20");
    assert_eq!(page.fields()[0].text, "20");
    assert!(page.made().len() > 3);
    assert_eq!(page.head().count, format!("values: {}", page.made().len()));
    assert!(page.said().contains("Alt+Shift+N"));
    assert!(!page.is_ready());

    page.step_start(Step::Down);
    let chosen = page.chosen().expect("a limit makes values");
    assert!(chosen.start.is_some(), "it starts from the second");

    // In use, from the second: the page says so and marks it.
    let changed = page.told(Now {
        rule: Some(chosen.rule),
        next: chosen.start,
        keys: None,
    });
    assert!(changed.list, "the list says which generator is in use");
    assert_eq!(next_ones(&page), [1]);
    assert!(page.lines()[1].in_use);
    assert!(page.is_ready(), "the button has nothing left to do");
    assert!(page.said().starts_with("Click a field in any app"));

    // From another value of the same set there is something to press it for.
    page.step_start(Step::Down);
    assert!(!page.is_ready());
    assert!(page.said().starts_with("They are typed in this order"));

    // Another limit typed after it is not the one in use.
    fill_in(&mut page, 0, "0");
    assert_eq!(page.fields()[0].text, "200");
    assert!(next_ones(&page).is_empty());
}

#[test]
fn what_is_typed_stays_while_another_generator_is_looked_at() {
    let mut page = GeneratorsPage::new(Now::default());
    fill_in(&mut page, 0, "255");
    search(&mut page, "date");
    assert_eq!(page.head().name, "Date range");
    assert_eq!(page.fields()[0].text, "");
    assert!(page.wipe());
    page.step(Step::Up);
    page.step(Step::Up);
    assert_eq!(page.head().name, "Length limit");
    assert_eq!(page.fields()[0].text, "255");
}

#[test]
fn it_opens_on_the_rule_in_use() {
    let mut page = GeneratorsPage::new(Now::default());
    search(&mut page, "number");
    fill_in(&mut page, 1, "9");
    let rule = page.chosen().expect("a most makes values").rule;

    let page = GeneratorsPage::new(Now {
        rule: Some(rule),
        next: None,
        keys: None,
    });
    assert_eq!(page.head().name, "Number range");
    assert_eq!(page.fields()[1].text, "9");
    assert!(next_ones(&page).is_empty(), "at the end nothing is next");
    assert!(!page.is_ready(), "so the button starts the set again");
}

/// A person reads a length under the name of its unit, sees the character that
/// a code stands for, and is told which value types nothing.
#[test]
fn the_rows_say_what_is_typed_without_the_codes() {
    let mut page = GeneratorsPage::new(Now::default());
    fill_in(&mut page, 0, "20");
    let made = page.made();
    assert_eq!(page.column(), "Characters");
    assert_eq!(made[0].what, "0 \u{b7} nothing is typed");
    assert_eq!(made[0].both, "inside the limit \u{b7} nothing is typed");
    assert_eq!(made[2].what, "20");
    assert_eq!(made[2].both, "inside the limit \u{b7} characters: 20");
    assert!(made.iter().any(|line| line.name == "20 x U+0142 (\u{142})"));
    assert!(made.iter().any(|line| line.name == "20 x a"));
    assert!(page.aside().starts_with("A counterstring counts itself"));

    // An address is no counterstring, so nothing is said of one.
    page.choose(3, 1);
    assert!(!page.made().is_empty());
    assert_eq!(page.aside(), "");

    search(&mut page, "number");
    fill_in(&mut page, 0, "5");
    let made = page.made();
    assert_eq!(page.column(), "What is typed");
    assert_eq!(made[0].what, "nothing is typed");
    assert_eq!(made[2].what, "5");
}

#[test]
fn a_choice_is_counted_after_the_lines() {
    let mut page = GeneratorsPage::new(Now::default());
    fill_in(&mut page, 0, "20");
    let units = page.fields()[2].options.len();
    assert!(page.choose(2, units - 1).value);
    assert_eq!(page.fields()[2].chosen, units - 1);
    for (field, option) in [(2, units - 1), (2, units), (0, 1), (9, 0)] {
        assert_eq!(page.choose(field, option), Changed::NOTHING);
    }
}

/// What a person can do on the page, for the property below.
#[derive(Debug, Clone)]
enum Did {
    Typed(usize, String),
    Searched(String),
    Wiped,
    Chose(usize, usize),
    Picked(usize),
    Stepped(Step),
    Started(Step),
    Clicked(usize),
    Reworded,
}

fn did() -> impl Strategy<Value = Did> {
    let steps = || {
        prop::sample::select(vec![
            Step::Up,
            Step::Down,
            Step::PageUp,
            Step::PageDown,
            Step::First,
            Step::Last,
            Step::In,
            Step::Out,
        ])
    };
    let keys = || {
        prop_oneof![
            4 => "[0-9]",
            1 => "[-.,/a-zł ]",
            1 => Just(BACKSPACE.to_owned()),
        ]
    };
    prop_oneof![
        6 => (0usize..6, keys()).prop_map(|(field, key)| Did::Typed(field, key)),
        1 => keys().prop_map(Did::Searched),
        1 => Just(Did::Wiped),
        1 => (0usize..6, 0usize..6).prop_map(|(field, option)| Did::Chose(field, option)),
        1 => (0usize..8).prop_map(Did::Picked),
        1 => steps().prop_map(Did::Stepped),
        1 => steps().prop_map(Did::Started),
        1 => (0usize..40).prop_map(Did::Clicked),
        1 => Just(Did::Reworded),
    ]
}

proptest! {
    /// Whatever is typed and clicked, the page says either values or why there
    /// are none, starts from one it lists, and hands on what it shows.
    #[test]
    fn it_always_says_values_or_why_there_are_none(what in prop::collection::vec(did(), 0..40)) {
        let mut page = GeneratorsPage::new(Now::default());
        for one in what {
            match one {
                Did::Typed(field, key) => { page.typed(field, press(&key)); }
                Did::Searched(key) => { page.press(press(&key)); }
                Did::Wiped => { page.wipe(); }
                Did::Chose(field, option) => { page.choose(field, option); }
                Did::Picked(row) => { page.pick(row); }
                Did::Stepped(step) => { page.step(step); }
                Did::Started(step) => { page.step_start(step); }
                Did::Clicked(row) => { page.start_at(row); }
                Did::Reworded => { page.reword(); }
            }
            let made = page.made();
            let why = page.form().empty_text();
            prop_assert_eq!(made.is_empty(), !why.is_empty());
            prop_assert_eq!(made.is_empty(), page.said() == why);
            prop_assert_eq!(made.is_empty(), page.chosen().is_none());
            prop_assert!(!(made.is_empty() && page.is_ready()));
            prop_assert_eq!(page.start().is_none(), made.is_empty());
            prop_assert!(page.start().is_none_or(|at| at < made.len()));
        }
    }
}
