//! The page walked by its keys, clicks and pastes.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use nkb_core::inspect::items_of_utf8;
use proptest::prelude::*;

use super::*;
use crate::tool_text::BOX_LIMIT;

fn press(text: &str) -> KeyPress<'_> {
    KeyPress {
        text,
        control: false,
        alt: false,
        meta: false,
    }
}

fn page() -> ToolsPage {
    ToolsPage::new(Kept::default())
}

/// The counts of a box that has a text.
fn numbers(of: &BoxView) -> [usize; 4] {
    let counted = of.counted.as_ref().expect("the box has a text");
    [
        counted.characters,
        counted.code_points,
        counted.bytes,
        counted.utf16_units,
    ]
}

#[test]
fn it_opens_on_the_inspector_and_says_what_to_do() {
    let page = page();
    assert_eq!(page.tool(), Tool::Inspect);
    assert_eq!(page.head().name, "Inspect a text");
    let boxes = page.boxes();
    assert_eq!(boxes.len(), 1);
    assert_eq!(boxes[0].name, "Text");
    assert_eq!(boxes[0].counted, None, "nothing is counted of nothing");
    assert!(boxes[0].next);
    assert_eq!(page.row_count(), 0);
    assert_eq!(
        page.nothing(),
        "Type or paste a text to see its characters."
    );
}

#[test]
fn a_text_is_counted_and_listed_character_by_character() {
    let mut page = page();
    let before = page.edits();
    assert_eq!(page.typed(BoxId::Inspect, "a"), Ok(Changed::VALUE));
    let pasted = items_of_utf8("\u{200B}".as_bytes());
    assert_eq!(page.pasted(BoxId::Inspect, pasted), Ok(Changed::VALUE));
    assert!(page.edits() > before);

    let boxes = page.boxes();
    assert_eq!(numbers(&boxes[0]), [2, 2, 4, 2]);
    assert!(!boxes[0].next);
    let said = boxes[0].counted.as_ref().expect("there is a text");
    assert_eq!(said.hard_to_see, "zero-width \u{d7} 1");
    assert_eq!(page.row_count(), 2);
    assert_eq!(page.rows(1, 5)[0].name, "ZERO WIDTH SPACE");
    assert_eq!(page.nothing(), "");

    assert_eq!(page.erase_last(BoxId::Inspect), Changed::VALUE);
    assert_eq!(page.row_count(), 1);
    assert_eq!(page.clear(BoxId::Inspect), Changed::VALUE);
    assert_eq!(page.clear(BoxId::Inspect), Changed::NOTHING);
    assert_eq!(page.erase_last(BoxId::Inspect), Changed::NOTHING);
    assert_eq!(page.boxes()[0].counted, None);
}

#[test]
fn the_comparison_waits_for_two_texts_then_judges_them() {
    let mut page = page();
    assert_eq!(page.next_tool(), Changed::ALL);
    assert_eq!(page.tool(), Tool::Compare);
    let boxes: Vec<_> = page
        .boxes()
        .iter()
        .map(|one| (one.name, one.next))
        .collect();
    assert_eq!(boxes, [("First text", true), ("Second text", false)]);
    assert_eq!(page.judged(), None);

    page.typed(BoxId::First, "Caf\u{E9}").expect("it fits");
    assert!(page.boxes()[1].next, "the second is the one to fill now");
    assert_eq!(
        page.nothing(),
        "Type or paste the second text to compare the two."
    );
    page.typed(BoxId::Second, "Cafe\u{301}").expect("it fits");
    let judged = page.judged().expect("both are there");
    assert!(!judged.same);
    assert!(judged.sentence.contains("NFC"));
    assert_eq!(page.row_count(), 4, "the heading and its three characters");
    assert_eq!(page.nothing(), "");

    page.clear(BoxId::Second);
    page.typed(BoxId::Second, "Caf\u{E9}").expect("it fits");
    let judged = page.judged().expect("both are there");
    assert!(judged.same);
    assert_eq!((page.row_count(), page.nothing()), (0, ""));

    assert_eq!(page.next_tool(), Changed::ALL, "round to the first");
    assert_eq!(page.judged(), None, "the inspector judges nothing");
    assert_eq!(page.previous_tool(), Changed::ALL);
    assert_eq!(page.tool(), Tool::Compare);
}

#[test]
fn a_full_box_takes_nothing_and_stays_as_it_was() {
    let mut page = page();
    let many = vec![Item::Scalar('a'); BOX_LIMIT];
    page.pasted(BoxId::Inspect, many).expect("it just fits");
    assert_eq!(page.room(BoxId::Inspect), 0);
    let edits = page.edits();
    assert_eq!(page.typed(BoxId::Inspect, "b"), Err(Full));
    assert_eq!(page.edits(), edits);
    assert_eq!(page.row_count(), BOX_LIMIT);
    let last = page.rows(BOX_LIMIT - 1, 9);
    assert_eq!(last.len(), 1);
    assert_eq!(last[0].lead, BOX_LIMIT.to_string());
    let shown = &page.boxes()[0];
    assert!(shown.left_out.contains(&BOX_LIMIT.to_string()));
    assert!(shown.coded.chars().count() < 200, "both ends of it");
}

#[test]
fn the_texts_and_the_tool_come_back_with_the_next_window() {
    let mut page = page();
    page.typed(BoxId::Inspect, "one").expect("it fits");
    page.next_tool();
    page.typed(BoxId::Second, "two").expect("it fits");
    let kept = page.keep();

    let back = ToolsPage::new(kept);
    assert_eq!(back.tool(), Tool::Compare);
    assert_eq!(back.text(BoxId::Second).items().len(), 3);
    assert_eq!(numbers(&back.boxes()[1]), [3, 3, 3, 3]);
    assert_eq!(back.text(BoxId::Inspect).items().len(), 3);
    assert!(back.text(BoxId::First).is_empty());
}

#[test]
fn a_search_finds_a_tool_by_what_it_is_for() {
    let mut page = page();
    for letter in ["d", "i", "f", "f", "e", "r"] {
        assert!(page.press(press(letter)).0);
    }
    assert_eq!(page.tool(), Tool::Compare);
    assert_eq!(page.enter(), None, "Enter goes to its box");
    assert!(page.wipe());
    assert_eq!(page.tool(), Tool::Compare, "what was found stays");
}

#[test]
fn the_box_shows_a_code_for_what_cannot_be_seen() {
    let mut page = page();
    page.typed(BoxId::Inspect, "a\u{202E}b").expect("it fits");
    let coded = &page.boxes()[0].coded;
    assert!(coded.contains("202E"), "{coded}");
    assert!(!coded.contains('\u{202E}'));
}

/// What a person can do on the page.
#[derive(Debug, Clone)]
enum Did {
    Typed(BoxId, String),
    Pasted(BoxId, Vec<u8>),
    Erased(BoxId),
    Cleared(BoxId),
    Searched(String),
    Wiped,
    Picked(usize),
    Stepped(Step),
    Next,
    Previous,
    Reworded,
    Reopened,
}

fn a_box() -> impl Strategy<Value = BoxId> {
    prop::sample::select(BoxId::ALL.to_vec())
}

fn did() -> impl Strategy<Value = Did> {
    let step = prop::sample::select(vec![
        Step::Up,
        Step::Down,
        Step::PageUp,
        Step::PageDown,
        Step::First,
        Step::Last,
        Step::In,
        Step::Out,
    ]);
    prop_oneof![
        3 => (a_box(), any::<String>()).prop_map(|(of, text)| Did::Typed(of, text)),
        3 => (a_box(), prop::collection::vec(any::<u8>(), 0..40))
            .prop_map(|(of, bytes)| Did::Pasted(of, bytes)),
        2 => a_box().prop_map(Did::Erased),
        1 => a_box().prop_map(Did::Cleared),
        2 => "[a-z ]{1}|\u{8}".prop_map(Did::Searched),
        1 => Just(Did::Wiped),
        2 => (0usize..5).prop_map(Did::Picked),
        2 => step.prop_map(Did::Stepped),
        1 => Just(Did::Next),
        1 => Just(Did::Previous),
        1 => Just(Did::Reworded),
        1 => Just(Did::Reopened),
    ]
}

proptest! {
    /// Whatever is typed, pasted and clicked, the page has a row or a sentence
    /// that says why not, a slice of its rows is the same slice of all of them,
    /// and a box never says that it is empty when it is not.
    #[test]
    fn it_always_has_rows_or_says_why_not(what in prop::collection::vec(did(), 0..30)) {
        let mut page = page();
        for one in what {
            let edits = page.edits();
            let changed = match one {
                Did::Typed(of, text) => page.typed(of, &text).unwrap_or(Changed::NOTHING),
                Did::Pasted(of, bytes) => {
                    page.pasted(of, items_of_utf8(&bytes)).unwrap_or(Changed::NOTHING)
                }
                Did::Erased(of) => page.erase_last(of),
                Did::Cleared(of) => page.clear(of),
                Did::Searched(key) => page.press(press(&key)).1,
                Did::Wiped => { page.wipe(); Changed::ALL }
                Did::Picked(row) => page.pick(row),
                Did::Stepped(step) => page.step(step),
                Did::Next => page.next_tool(),
                Did::Previous => page.previous_tool(),
                Did::Reworded => page.reword(),
                Did::Reopened => { page = ToolsPage::new(page.keep()); Changed::ALL }
            };
            prop_assert!(changed.anything() || page.edits() == edits);

            let count = page.row_count();
            let same = page.judged().is_some_and(|judged| judged.same);
            prop_assert_eq!(count == 0 && !same, !page.nothing().is_empty());
            prop_assert_eq!(page.rows(0, count + 3).len(), count);
            let middle = count / 2;
            prop_assert_eq!(page.rows(middle, 4), {
                let mut all = page.rows(0, count);
                let mut rest = all.split_off(middle);
                rest.truncate(4);
                rest
            });
            for (at, shown) in page.boxes().iter().enumerate() {
                let of = page.box_at(at).expect("every box shown has a name");
                let empty = page.text(of).is_empty();
                prop_assert_eq!(empty, shown.counted.is_none());
                prop_assert_eq!(empty, shown.coded.is_empty());
                prop_assert_eq!(empty, shown.plain.is_empty());
            }
        }
    }
}
