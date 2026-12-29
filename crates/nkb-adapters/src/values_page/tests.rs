//! The page walked by its keys and clicks, over the packs the program carries.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use nkb_app::browse_packs::{Listing, PackEntry, list_packs};
use nkb_app::ports::{CatalogueCoverage, CatalogueSource, PackOrigin, SourceError};
use nkb_core::calendar::Day;
use nkb_core::identity::ValueKey;
use proptest::prelude::*;

use super::*;
use crate::query::BACKSPACE;
use crate::side_list::LineKind;
use crate::{BuiltInCatalogue, TomlPackFormat};

/// 2026-10-15, so that a value with a date previews the same in every run.
const TODAY: Day = Day::from_days_since_1970(20_741);

fn listing() -> Listing {
    list_packs(&BuiltInCatalogue::new(), &TomlPackFormat).expect("the built-in catalogue lists")
}

fn library() -> Library {
    Library::of(Ok(listing()), TODAY, Vec::new())
}

fn key(pack: &str, value: &str) -> ValueKey {
    ValueKey {
        pack: pack.to_owned(),
        value: value.to_owned(),
    }
}

/// The program as it runs: whitespace in use at its second value, one value of
/// another pack chosen before.
fn now() -> Now {
    let whitespace = library();
    let at = whitespace.position("whitespace").expect("a shipped pack");
    Now {
        pack: Some("whitespace".to_owned()),
        next: Some(whitespace.packs[at].values()[1].id.clone()),
        recent: vec![key("numbers-extreme", "js-safe-plus-one")],
        keys: Some("Alt+Shift+N".to_owned()),
        made: false,
    }
}

fn page() -> ValuesPage {
    ValuesPage::new(library(), now())
}

fn type_in(page: &mut ValuesPage, text: &str) {
    for c in text.chars() {
        let (ours, _) = page.press(press(&c.to_string()));
        assert!(ours, "{c:?} belongs to the search");
    }
}

fn press(text: &str) -> KeyPress<'_> {
    KeyPress {
        text,
        control: false,
        alt: false,
        meta: false,
    }
}

fn names(page: &ValuesPage) -> Vec<String> {
    page.lines().into_iter().map(|line| line.name).collect()
}

fn chosen(page: &ValuesPage) -> String {
    page.shown_key().expect("a value is shown").text()
}

#[test]
fn it_opens_on_the_pack_in_use_and_the_value_that_comes_next() {
    let page = page();
    let lines = page.lines();
    assert_eq!(lines[0].name, "Recently used");
    assert_eq!(lines[0].kind, LineKind::Group { open: true });
    assert_eq!(lines[1].name, "Whitespace");
    assert!(lines[1].in_use, "the pack in use says so");
    assert_eq!(page.shown_row(), Some(1));
    assert_eq!(page.value(), Some(1));
    assert_eq!(page.next_value(), Some(1));
    let detail = page.detail();
    assert!(detail.next);
    assert_eq!(
        detail.how,
        "Click a field in any app and press Alt+Shift+N. The values below it follow."
    );
    assert_eq!(detail.next_now, "", "it is this one");
    // Every other group is closed, and says how much is in it.
    let groups: Vec<_> = lines.iter().skip(3).collect();
    assert!(
        groups
            .iter()
            .all(|line| line.kind == LineKind::Group { open: false }),
        "{groups:?}"
    );
    assert_eq!(groups[0].name, "People and accounts");
    assert_eq!(groups[0].trailing, "packs: 6");
}

#[test]
fn a_program_that_was_never_used_opens_on_the_first_group() {
    let page = ValuesPage::new(library(), Now::default());
    assert_eq!(names(&page)[0], "People and accounts");
    assert_eq!(page.shown_row(), Some(1));
    assert_eq!(page.detail().next_now, "No value is next to type now.");
}

#[test]
fn the_arrows_walk_the_list_and_the_right_one_goes_to_the_values() {
    let mut page = page();
    assert!(page.step(Step::Up).value);
    assert_eq!(page.cursor_row(), Some(0), "the group is a stop too");
    assert_eq!(
        page.shown_row(),
        Some(1),
        "and the pack stays on the screen"
    );
    assert_eq!(page.step(Step::Up), Changed::NOTHING, "the list ends there");
    page.step(Step::Down);
    assert_eq!(chosen(&page), now_key().text());

    page.step(Step::In);
    assert!(page.in_values());
    page.step(Step::Down);
    assert_eq!(page.value(), Some(2));
    page.step(Step::Last);
    assert_eq!(page.step(Step::Down), Changed::NOTHING);
    page.step(Step::Out);
    assert!(!page.in_values());

    // Down to another pack shows that one from its first value.
    let changed = page.step(Step::Down);
    assert!(changed.page && changed.value && !changed.list);
    assert_eq!(page.head().name, "Extreme numbers");
    assert_eq!(page.value(), Some(0));
}

fn now_key() -> ValueKey {
    let now = now();
    key(
        &now.pack.expect("a pack is in use"),
        &now.next.expect("and has a next value"),
    )
}

#[test]
fn a_group_opens_and_closes_and_keeps_what_is_on_the_right() {
    let mut page = page();
    let before = (page.head(), page.values().len(), page.detail());
    let changed = page.pick(0);
    assert!(changed.list && !changed.page);
    assert_eq!(page.lines()[0].kind, LineKind::Group { open: false });
    assert_eq!(page.cursor_row(), Some(0), "the arrows come to the group");
    assert_eq!(
        (page.head(), page.values().len(), page.detail()),
        before,
        "closing a group is not choosing"
    );
    // Closed away, the pack in use is still marked, once, on a group.
    let marked: Vec<_> = page.lines().into_iter().filter(|l| l.in_use).collect();
    assert_eq!(marked.len(), 1, "{marked:?}");
    assert_eq!(marked[0].name, "Text and characters");

    page.step(Step::In);
    assert_eq!(page.lines()[0].kind, LineKind::Group { open: true });
    page.step(Step::Down);
    page.step(Step::Out);
    assert_eq!(page.cursor_row(), Some(0), "left goes to the group first");
    page.step(Step::Out);
    assert_eq!(page.lines()[0].kind, LineKind::Group { open: false });
}

#[test]
fn letters_search_at_once_and_show_the_first_answer() {
    let mut page = page();
    type_in(&mut page, "zero width");
    let lines = page.lines();
    assert_eq!(page.found(), format!("Found: {}", answers(&page)));
    let row = page.shown_row().expect("an answer is chosen");
    assert_ne!(lines[row].kind, LineKind::Heading);
    assert!(
        lines.iter().any(|line| !line.name_marked.is_empty()),
        "what was found is marked: {lines:?}"
    );
    assert_eq!(page.detail().name, lines[row].name);

    // Cleared, the list is whole again and the answer is still on the right.
    let found = chosen(&page);
    assert!(page.wipe());
    assert!(!page.wipe(), "there is nothing left to clear");
    assert_eq!(chosen(&page), found);
    assert_eq!(page.found(), "");
    let row = page.shown_row().expect("its pack is in sight");
    assert_eq!(page.lines()[row].name, page.head().name);
}

fn answers(page: &ValuesPage) -> usize {
    page.lines()
        .iter()
        .filter(|line| line.kind != LineKind::Heading)
        .count()
}

#[test]
fn a_value_is_found_by_the_code_a_bug_report_holds() {
    let mut page = page();
    type_in(&mut page, "\\u{200b}");
    let lines = page.lines();
    let value = lines
        .iter()
        .find(|line| line.sample)
        .unwrap_or_else(|| panic!("a value holds that character: {lines:?}"));
    assert!(value.below_marked.contains("\\u{200B}"), "{value:?}");
    assert_eq!(value.trailing, "", "the row shows why it is here");
}

#[test]
fn a_row_found_by_what_it_does_not_show_says_where() {
    let mut page = page();
    type_in(&mut page, "locale-pl");
    let lines = page.lines();
    assert_eq!(lines[1].trailing, "in its id", "{lines:?}");
}

#[test]
fn a_search_with_no_answer_chooses_nothing() {
    let mut page = page();
    type_in(&mut page, "no value has these letters");
    let before = chosen(&page);
    assert_eq!(page.lines(), []);
    assert_eq!(page.found(), "Found: 0");
    assert_eq!(page.enter(), Entered::Stayed(Changed::NOTHING));
    assert_eq!(page.step(Step::Down), Changed::NOTHING);
    assert_eq!(page.step(Step::Last), Changed::NOTHING);
    // The canary for the line above: with the list back, Enter does choose.
    page.wipe();
    assert_eq!(chosen(&page), before);
    assert!(matches!(page.enter(), Entered::Use(_)));
}

#[test]
fn enter_uses_what_is_shown_and_opens_a_group() {
    let mut page = page();
    page.step(Step::Up);
    assert!(matches!(page.enter(), Entered::Stayed(changed) if changed.list));
    page.enter();
    page.step(Step::Down);
    page.step(Step::Down);
    let Entered::Use(chosen) = page.enter() else {
        panic!("a pack is shown, so its first value is used");
    };
    assert_eq!(chosen.pack, "numbers-extreme");
}

#[test]
fn a_pack_chosen_elsewhere_is_marked_without_moving_anything() {
    let mut page = page();
    let (rows, shown) = (names(&page), chosen(&page));
    let changed = page.told(Now {
        pack: Some("numbers-extreme".to_owned()),
        next: Some("js-safe-plus-one".to_owned()),
        ..now()
    });
    assert!(changed.list && changed.value && !changed.page);
    assert_eq!((names(&page), chosen(&page)), (rows, shown));
    assert!(!page.detail().next);
    let detail = page.detail();
    assert_eq!(
        detail.how,
        "Then click a field in any app and press Alt+Shift+N."
    );
    let said = detail.next_now;
    assert!(
        said.starts_with("Next to type now: ") && said.ends_with("(Extreme numbers)"),
        "{said}"
    );
    assert!(!page.told(page.now.clone()).anything());
}

/// The window reads the packs again each time it opens and after a change of
/// the folders: a person finds what they left.
#[test]
fn packs_read_again_keep_the_search_the_value_and_the_open_groups() {
    let mut page = page();
    assert!(!page.read_again(library(), false).anything(), "nothing new");

    type_in(&mut page, "admin");
    page.step(Step::Down);
    page.step(Step::Down);
    let (query, shown) = (page.query().to_owned(), chosen(&page));
    let mut fewer = library();
    fewer.packs.retain(|pack| pack.id != "versions");
    assert_eq!(page.read_again(fewer, false), Changed::ALL);
    assert_eq!((page.query().to_owned(), chosen(&page)), (query, shown));

    page.wipe();
    let last = page.lines().len() - 1;
    page.pick(last);
    let (rows, shown) = (names(&page), chosen(&page));
    page.read_again(library(), true);
    assert_eq!(chosen(&page), shown);
    assert!(rows.iter().all(|row| names(&page).contains(row)));
}

/// A pack of a folder that is gone takes nothing else with it.
#[test]
fn a_shown_pack_that_is_gone_gives_way_to_the_pack_in_use() {
    let mut page = page();
    type_in(&mut page, "invoice");
    let gone = page.shown_key().expect("something is found").pack;
    page.wipe();
    let mut without = library();
    without.packs.retain(|pack| pack.id != gone);
    page.read_again(without, false);
    assert_eq!(page.shown_key().map(|key| key.pack), now().pack);
}

/// The Copy button hands over the value on the right, whatever pack is in use.
#[test]
fn the_shown_value_is_handed_over_whole() {
    let mut page = page();
    page.pick_value(3);
    let shown = page.shown_value().expect("a value is shown");
    assert_eq!(Some(&shown.key), page.shown_key().as_ref());
    assert_eq!(shown.name, page.detail().name);
    assert_eq!(shown.on, TODAY);
}

/// Nothing is below the last value, so the page does not promise more.
#[test]
fn the_last_value_promises_none_after_it() {
    let mut page = page();
    let last = page.values().len() - 1;
    page.pick_value(last);
    let key = page.shown_key().expect("a value is shown");
    page.told(Now {
        next: Some(key.value),
        ..now()
    });
    let detail = page.detail();
    assert!(detail.next);
    assert_eq!(
        detail.how,
        "Click a field in any app and press Alt+Shift+N."
    );
}

#[test]
fn values_made_for_a_limit_are_said_to_be_next() {
    let mut page = page();
    page.told(Now {
        next: None,
        made: true,
        ..now()
    });
    assert_eq!(
        page.detail().next_now,
        "Next to type now: a value you made with a generator."
    );
}

/// A pack that does not load is listed, says why, and has nothing to choose.
#[test]
fn a_pack_that_does_not_load_says_so_and_cannot_be_used() {
    let origin = |source| PackOrigin {
        source,
        overrides: Vec::new(),
    };
    let listing = Listing {
        entries: vec![
            PackEntry::Refused {
                id: "broken".to_owned(),
                errors: 3,
                origin: origin(CatalogueSource::Own),
            },
            PackEntry::Unreadable {
                id: "gone".to_owned(),
                reason: SourceError::Unreadable,
                origin: origin(CatalogueSource::Team),
            },
        ],
        coverage: CatalogueCoverage {
            consulted: vec![CatalogueSource::Own],
            skipped: Vec::new(),
            misnamed: Vec::new(),
        },
    };
    let mut page = ValuesPage::new(Library::of(Ok(listing), TODAY, Vec::new()), Now::default());
    assert_eq!(
        names(&page),
        ["Your own packs", "broken", "Packs of your team"]
    );
    assert_eq!(page.head().mark, "does not load");
    assert!(page.head().about.contains("3"), "{}", page.head().about);
    assert_eq!(page.values(), []);
    assert_eq!(page.detail(), Detail::default());
    assert_eq!(page.step(Step::In), Changed::NOTHING);
    assert_eq!(page.enter(), Entered::Stayed(Changed::NOTHING));
}

#[test]
fn a_page_with_no_packs_says_why() {
    for (library, said) in [
        (Library::being_read(TODAY), "Reading the packs"),
        (
            Library::of(Err(SourceError::Unreadable), TODAY, Vec::new()),
            "could not be read",
        ),
    ] {
        let mut page = ValuesPage::new(library, now());
        assert!(page.nothing().contains(said), "{}", page.nothing());
        assert_eq!(page.lines(), []);
        assert_eq!(page.enter(), Entered::Stayed(Changed::NOTHING));
        // Letters typed now are kept for the page that has the packs.
        type_in(&mut page, "zero");
        let page = ValuesPage::new(super::tests::library(), now()).with_query(page.query());
        assert_ne!(page.found(), "Found: 0");
    }
}

/// What a value says about itself, on the values the owner's example used.
#[test]
fn a_value_says_what_is_in_it() {
    let mut page = page();
    type_in(&mut page, "zero-width-space-x3");
    let row = page
        .lines()
        .iter()
        .position(|line| line.sample)
        .expect("the value is found by its id");
    page.pick(row);
    let detail = page.detail();
    assert!(detail.has_unseen);
    assert!(detail.preview.contains("\\u{200B}"), "{}", detail.preview);
    assert!(!detail.looks.is_empty(), "short enough to show as it is");
    assert_eq!(page.signs()[0].code, "U+200B");
    assert_eq!(page.signs()[0].name, "ZERO WIDTH SPACE");
    assert!(page.signs()[0].unseen);
    assert!(!detail.breaks.is_empty() && !detail.expects.is_empty());
}

/// Every value of every pack can be shown, and no line of the page holds a
/// character nobody can see - the text itself, drawn apart, aside.
#[test]
fn every_shipped_value_can_be_shown() {
    let library = library();
    for at in 0..library.packs.len() {
        let mut page = page();
        page.shown = Some(Shown { pack: at, value: 0 });
        for value in 0..page.values().len() {
            page.pick_value(value);
            let detail = page.detail();
            assert!(!detail.name.is_empty() && !detail.preview.is_empty());
            assert!(!detail.characters.is_empty() && !detail.bytes.is_empty());
            for line in [&detail.name, &detail.breaks, &detail.expects] {
                let unseen = |c: char| c != ' ' && nkb_core::preview::is_invisible(c);
                let unseen = line.chars().any(unseen);
                assert!(!unseen, "{}: {line:?}", chosen(&page));
            }
            for sign in page.signs() {
                assert_eq!(sign.unseen, sign.shown.is_empty(), "{sign:?}");
            }
        }
    }
}

#[derive(Debug, Clone)]
enum Act {
    Step(Step),
    Press(&'static str),
    Wipe,
    Pick(usize),
    PickValue(usize),
    Enter,
    /// The packs are read again, and one of them is gone.
    ReadWithout(usize),
}

fn act() -> impl Strategy<Value = Act> {
    use Step::{Down, First, In, Last, Out, PageDown, PageUp, Up};
    prop_oneof![
        prop::sample::select(vec![Up, Down, PageUp, PageDown, First, Last, In, Out])
            .prop_map(Act::Step),
        prop::sample::select(vec!["a", "s", "z", " ", "\\", "0", "\u{17C}", BACKSPACE])
            .prop_map(Act::Press),
        Just(Act::Wipe),
        (0usize..60).prop_map(Act::Pick),
        (0usize..30).prop_map(Act::PickValue),
        Just(Act::Enter),
        (0usize..FEW.len()).prop_map(Act::ReadWithout),
    ]
}

const FEW: [&str; 4] = ["whitespace", "numbers-extreme", "usernames", "injections"];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Whatever is pressed and clicked, in any order: the rows the window is
    /// told to mark are rows of the list, and what Enter takes is on the page.
    #[test]
    fn no_order_of_keys_and_clicks_loses_the_place(acts in prop::collection::vec(act(), 1..60)) {
        // A handful is enough to walk between, and a search of them is quick.
        let mut few = library();
        few.packs.retain(|pack| FEW.contains(&pack.id.as_str()));
        let mut page = ValuesPage::new(few.clone(), now());
        for act in acts {
            match act {
                Act::Step(step) => { page.step(step); }
                Act::Press(text) => { page.press(press(text)); }
                Act::Wipe => { page.wipe(); }
                Act::Pick(row) => { page.pick(row); }
                Act::PickValue(value) => { page.pick_value(value); }
                Act::ReadWithout(gone) => {
                    let mut left = few.clone();
                    left.packs.retain(|pack| pack.id != FEW[gone]);
                    let query = page.query().to_owned();
                    page.read_again(left, false);
                    prop_assert_eq!(page.query(), query);
                }
                Act::Enter => {
                    let shown = page.shown_key();
                    if let Entered::Use(used) = page.enter() {
                        prop_assert_eq!(Some(used), shown);
                    }
                }
            }
            let (lines, values) = (page.lines(), page.values());
            for row in [page.at(), page.shown_row(), page.cursor_row()].into_iter().flatten() {
                prop_assert!(row < lines.len());
                prop_assert!(lines[row].kind != LineKind::Heading);
            }
            prop_assert!(page.at().is_some() || lines.is_empty());
            if let Some(value) = page.value() {
                prop_assert!(value < values.len());
                prop_assert_eq!(&page.detail().name, &values[value].name);
            }
            prop_assert!(!page.in_values() || !values.is_empty());
        }
    }
}
