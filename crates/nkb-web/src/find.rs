//! "Find a value" in the panel: the program's value window - the picker over
//! the packs, its query and its selected row - over the packs this extension
//! carries, and what a choice there does to what the extension keeps, as a
//! choice in the program's window does (`UX2`, `D209`).
//!
//! # The window's place is a text, like the settings and the session
//!
//! The panel keeps where the window stands - the query, the open folds, the
//! selected row - as text this module writes ([`read`], [`write`]), and hands
//! it back with every key press and click. The module builds the picker anew
//! each time and stands it where the text says, as it builds the sequence anew
//! for every press. Nothing about the window outlives the panel: the program's
//! window, too, starts folded at every opening.
//!
//! # A line, not a field
//!
//! The query is typed into a line the panel draws, never into a text field,
//! for the reason the program's window has none (`OBS-145`): a page's field
//! pastes on its own, and the extension reads no clipboard (plan 3.5). The
//! browser names the keys it reports, so the names the program's field takes
//! are read here ([`Key`]), and everything else goes to the query as the
//! program's does.

use std::cell::RefCell;

use nkb_adapters::TomlPackFormat;
use nkb_adapters::i18n::browser::{BrowserLabel, ImportLabel, browser_label, import_label};
use nkb_adapters::i18n::{PacksLabel, packs_label, value_gone};
use nkb_adapters::picker::{Badge, Chosen, PackChoices, PackPicker, Row, RowKind, Stance};
use nkb_adapters::query::{BACKSPACE, KeyPress, Pressed};
use nkb_app::browse_packs::list_packs;
use nkb_app::{UpcomingValue, note_used};
use nkb_core::boundary::FieldRule;
use nkb_core::calendar::Day;
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::identity::ValueKey;
use nkb_core::text::{SHOWN_NAME, shown_prose};

use crate::generator;
use crate::imported::Packs;
use crate::json;
use crate::model::Said;
use crate::press::held;
use crate::rule;
use crate::state::{Kept, Place, Session, Settings, Writer, records};
use crate::view::Shortcuts;

const FINDING: &str = "nkb-finding 1";

/// Where the window stands, and the rule the field in the page declared when
/// the window's shortcut opened it there - offered by the row of its generator
/// for as long as the window is open.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Finding {
    pub stance: Stance,
    pub field: Option<FieldRule>,
}

/// Where the window stands, from the text the panel kept. A text of another
/// form, or none, is a window just opened.
pub fn read(text: &str) -> Finding {
    let mut finding = Finding::default();
    let stance = &mut finding.stance;
    for record in records(text, FINDING) {
        match record.as_slice() {
            [tag, query] if tag == "query" => query.clone_into(&mut stance.query),
            [tag, pack] if tag == "open" => stance.open.push(pack.clone()),
            [tag] if tag == "recent" => stance.recent_open = true,
            [tag, at] if tag == "selected" => stance.selected = at.parse().ok(),
            [tag, declared @ ..] if tag == "field" => {
                let words: Vec<&str> = declared.iter().map(String::as_str).collect();
                finding.field = rule::of(&words);
            }
            _ => {}
        }
    }
    finding
}

/// The text the panel keeps for `finding`.
pub fn write(finding: &Finding) -> String {
    let stance = &finding.stance;
    let mut out = Writer::new(FINDING);
    out.record(&["query", &stance.query]);
    for pack in &stance.open {
        out.record(&["open", pack]);
    }
    if stance.recent_open {
        out.record(&["recent"]);
    }
    if let Some(at) = stance.selected {
        out.record(&["selected", &at.to_string()]);
    }
    if let Some(declared) = finding.field {
        out.record(&rule::words("field", declared));
    }
    out.done()
}

thread_local! {
    /// The packs as the window offers them, and the day their previews are
    /// of. The packs are part of the module and never change while it runs,
    /// and reading them - every file, a preview of every value - was most of
    /// the time a key in the window took: 16 ms of each call in Chrome 158,
    /// 1 ms with the packs kept (measured 2026-12-07). So they are read once
    /// a day rather than at every key. The window itself is still built anew
    /// from its text each time.
    static CHOICES: RefCell<Option<(Day, Packs, PackChoices)>> = const { RefCell::new(None) };
}

/// The packs this extension carries, as the window offers them on `today`.
fn choices(packs: &Packs, today: Day) -> PackChoices {
    CHOICES.with(|kept| {
        let mut kept = kept.borrow_mut();
        match kept.as_ref() {
            Some((day, read, choices)) if *day == today && read.same(packs) => choices.clone(),
            _ => {
                let choices =
                    PackChoices::of(list_packs(packs.catalogue(), &TomlPackFormat), today);
                *kept = Some((today, packs.clone(), choices.clone()));
                choices
            }
        }
    })
}

/// The picker over the packs this extension carries, opening on the pack in
/// use with the value the next press types marked - or, while the values of a
/// rule are in use, on the row of its generator, which names it. The row of
/// the generator the field's own rule is of offers that rule.
fn picker(kept: &Kept, finding: &Finding, today: Day) -> PackPicker {
    let Kept {
        settings,
        packs,
        session,
    } = kept;
    let held = held(settings, packs.catalogue(), session.place.as_ref(), today);
    let made = held.as_ref().and_then(|held| held.made);
    let next = held
        .as_ref()
        .and_then(|held| match held.advance.upcoming()? {
            UpcomingValue::Value { key, .. } => Some(key.value),
            UpcomingValue::EndOfPack { .. } => None,
        });
    PackPicker::over(
        choices(packs, today),
        held.as_ref()
            .filter(|held| held.made.is_none())
            .map(|held| held.pack.as_str()),
        next.as_deref(),
    )
    .with_rule(made)
    .with_field_rule(finding.field)
    .with_recent(&settings.recent)
    .at(&finding.stance)
}

/// What the panel draws of the window, as JSON text.
pub fn model(kept: &Kept, finding: &Finding, shortcuts: &Shortcuts, today: Day) -> String {
    let picker = picker(kept, finding, today)
        .with_restart_key(shortcuts.of(HotkeyAction::RestartPack).map(str::to_owned));
    let selected = picker.selected();
    let drawn = picker.rows();
    let rows = drawn
        .iter()
        .enumerate()
        .map(|(at, row)| row_json(row, selected == Some(at)));
    let hints = [
        (PacksLabel::KeyEnter, PacksLabel::UseSelected),
        (PacksLabel::KeyEscape, PacksLabel::Close),
        (PacksLabel::KeyArrows, PacksLabel::Move),
        (PacksLabel::KeyFold, PacksLabel::Fold),
    ]
    .into_iter()
    .map(|(key, does)| {
        json::Object::new()
            .text("key", packs_label(key))
            .text("does", packs_label(does))
            .close()
    });
    json::Object::new()
        .text("heading", packs_label(PacksLabel::Heading))
        .text("close", packs_label(PacksLabel::Close))
        .raw(
            "folder",
            &json::Object::new()
                .text("label", import_label(ImportLabel::Link))
                .text("does", "folder-open")
                .text("action", import_label(ImportLabel::LinkAction))
                .close(),
        )
        .text("current", packs_label(PacksLabel::InUse))
        .text("query", picker.query())
        .text("prompt", packs_label(PacksLabel::Search))
        .text("wake", browser_label(BrowserLabel::ClickToType))
        .text("summary", &picker.summary())
        .text("empty", &picker.empty_text())
        .raw("rows", &json::array(rows))
        .raw("hints", &json::array(hints))
        .close()
}

fn row_json(row: &Row, selected: bool) -> String {
    let kind = match row.kind {
        RowKind::Heading => "heading",
        RowKind::Fold => "fold",
        RowKind::Pack => "pack",
        RowKind::Value => "value",
        RowKind::Restart => "restart",
        RowKind::Generator => "generator",
        RowKind::OwnPacks => "own-packs",
    };
    json::Object::new()
        .text("kind", kind)
        .text("title", &row.title)
        .text("detail", &row.detail)
        .text_if("aside", row.aside.as_deref())
        .or_null("badge", row.badge.as_ref().map(badge_json))
        .flag("current", row.current)
        .flag("enabled", row.enabled)
        .text_if("key", row.key.as_deref())
        .raw(
            "fold",
            row.fold
                .map_or("null", |open| if open { "true" } else { "false" }),
        )
        .flag("tree", row.tree)
        .flag("child", row.child)
        .flag("selected", selected)
        .close()
}

fn badge_json(badge: &Badge) -> String {
    json::Object::new()
        .text("text", &badge.text)
        .flag("risky", badge.risky)
        .flag("current", badge.current)
        .close()
}

/// What a key the browser reports does in the window. The program's query
/// field takes the same six keys (`QueryField` in `field.slint`) and passes
/// every other one to the query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Key<'a> {
    Up,
    Down,
    Enter,
    Escape,
    Left,
    Right,
    /// A key for the query: a character, or Backspace.
    Query(KeyPress<'a>),
    /// A key the browser names that the window does not take - Tab, F5 - so
    /// it goes on to the browser.
    Other,
}

/// `key` is the browser's name for the key (`KeyboardEvent.key`), and
/// `modifiers` the ones held among `control`, `alt` and `meta`. The browser
/// reports the Command key of macOS as `meta`: a shortcut there as everywhere
/// else, so `Cmd+V` types no "v", as the query's rule wants (`is_shortcut`).
pub(crate) fn key_of<'a>(key: &'a str, modifiers: &[String]) -> Key<'a> {
    let held = |name: &str| modifiers.iter().any(|modifier| modifier == name);
    let press = |text: &'a str| KeyPress {
        text,
        control: held("control"),
        alt: held("alt"),
        meta: held("meta"),
    };
    match key {
        "ArrowUp" => Key::Up,
        "ArrowDown" => Key::Down,
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        "ArrowLeft" => Key::Left,
        "ArrowRight" => Key::Right,
        "Backspace" => Key::Query(press(BACKSPACE)),
        named if is_named(named) => Key::Other,
        typed => Key::Query(press(typed)),
    }
}

/// A key the browser names rather than a character it typed: the key values
/// of UI Events are words of letters and digits that start with a capital -
/// `Tab`, `F5`, `Dead`, `Unidentified`. A character is what the key typed:
/// `a`, `A`, `ą`, `@`.
fn is_named(key: &str) -> bool {
    key.chars().count() > 1
        && key.starts_with(|first: char| first.is_ascii_uppercase())
        && key
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
}

/// What a key press or a click in the window came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acted {
    /// Where the window stands now.
    pub finding: Finding,
    /// A pack, and a value in it, to make the one the next press types.
    pub choice: Option<(String, Option<String>)>,
    /// The window closes: a choice, the pack in use chosen, or Escape.
    pub close: bool,
    /// The press was the window's, so the browser does nothing else with it.
    pub taken: bool,
    /// The row of a generator was chosen: the text of the generator window it
    /// opens, with the rule the row offered typed in ([`generator::opened`]).
    pub generating: Option<String>,
    /// The row that adds the tester's own packs was chosen: the pack folder
    /// window opens over this one, which stays where it stands.
    pub folder: bool,
}

impl Acted {
    /// What `chosen` comes to in the window `picker` is now.
    fn of(picker: &PackPicker, field: Option<FieldRule>, chosen: Chosen) -> Self {
        let folder = chosen == Chosen::OwnPacks;
        let (choice, close, generating) = match chosen {
            Chosen::Pack(pack) => (Some((pack, None)), true, None),
            Chosen::Value { pack, value } | Chosen::Restart { pack, value } => {
                (Some((pack, Some(value))), true, None)
            }
            Chosen::InUse => (None, true, None),
            Chosen::Generator(opening) => (None, true, Some(generator::opened(opening))),
            Chosen::OwnPacks | Chosen::Folded | Chosen::Nothing => (None, false, None),
        };
        Self {
            finding: at(picker, field),
            choice,
            close,
            taken: true,
            generating,
            folder,
        }
    }

    fn stays(finding: Finding, taken: bool) -> Self {
        Self {
            finding,
            choice: None,
            close: false,
            taken,
            generating: None,
            folder: false,
        }
    }

    /// As JSON text: `finding`, the text to keep, `choose` with `pack` and
    /// `value` or null, `close`, `taken`, `generating` - the text of the
    /// generator window to open - where the row of a generator was chosen, and
    /// `folder`, whether the pack folder window opens.
    pub fn json(&self) -> String {
        let choose = self.choice.as_ref().map(|(pack, value)| {
            json::Object::new()
                .text("pack", pack)
                .text_if("value", value.as_deref())
                .close()
        });
        json::Object::new()
            .text("finding", &write(&self.finding))
            .or_null("choose", choose)
            .flag("close", self.close)
            .flag("taken", self.taken)
            .text_if("generating", self.generating.as_deref())
            .flag("folder", self.folder)
            .close()
    }
}

/// Where `picker` stands, with the field's rule the window keeps.
fn at(picker: &PackPicker, field: Option<FieldRule>) -> Finding {
    Finding {
        stance: picker.stance(),
        field,
    }
}

/// A key pressed in the window.
pub fn key(kept: &Kept, finding: &Finding, key: &str, modifiers: &[String], today: Day) -> Acted {
    let mut picker = picker(kept, finding, today);
    match key_of(key, modifiers) {
        Key::Up => picker.previous(),
        Key::Down => picker.next(),
        Key::Left => {
            picker.fold();
        }
        Key::Right => {
            picker.unfold();
        }
        Key::Enter => {
            let chosen = picker.enter();
            return Acted::of(&picker, finding.field, chosen);
        }
        Key::Escape => {
            return Acted {
                close: true,
                ..Acted::stays(at(&picker, finding.field), true)
            };
        }
        Key::Query(press) => {
            let taken = picker.press(press) != Pressed::NotOurs;
            return Acted::stays(at(&picker, finding.field), taken);
        }
        Key::Other => return Acted::stays(at(&picker, finding.field), false),
    }
    Acted::stays(at(&picker, finding.field), true)
}

/// A click on row `row` of the list as drawn.
pub fn click(kept: &Kept, finding: &Finding, row: usize, today: Day) -> Acted {
    let mut picker = picker(kept, finding, today);
    let chosen = picker.click(row);
    Acted::of(&picker, finding.field, chosen)
}

/// A click on the fold mark of row `row`: where the window stands after it.
pub fn toggle(kept: &Kept, finding: &Finding, row: usize, today: Day) -> Finding {
    let mut picker = picker(kept, finding, today);
    picker.toggle(row);
    at(&picker, finding.field)
}

/// What a choice in the window leaves, as the program's `choose_value` does.
///
/// A pack other than the one in use opens from its first value and is
/// remembered, and the value that went out last stays: a ticket is often
/// written after moving on (`UX-GUI-106`). Then the value chosen, if one was, becomes the one the next press
/// types, and the first of the recent values (`D106`). A value the pack does
/// not hold - a panel drawn before the extension was updated - moves nothing,
/// is not noted and is said: the next press must not type something the
/// tester did not choose.
pub fn choose(
    settings: Settings,
    packs: &Packs,
    session: Session,
    pack: &str,
    value: Option<&str>,
    today: Day,
) -> (Settings, Session) {
    // Values made for a rule are no pack, whatever they are called.
    let in_use = held(&settings, packs.catalogue(), session.place.as_ref(), today)
        .filter(|held| held.made.is_none())
        .map(|held| held.pack);
    let (mut settings, mut session) = if in_use.as_deref() == Some(pack) {
        let said = Vec::new();
        (settings, Session { said, ..session })
    } else {
        let settings = Settings {
            pack: Some(pack.to_owned()),
            ..settings
        };
        let last = session.last;
        (
            settings,
            Session {
                last,
                ..Session::default()
            },
        )
    };
    let Some(value) = value else {
        return (settings, session);
    };
    let Some(mut held) = held(&settings, packs.catalogue(), session.place.as_ref(), today) else {
        return (settings, session);
    };
    if held.advance.choose_next(value) {
        let position = held.advance.position();
        note_used(
            &mut settings.recent,
            ValueKey {
                pack: held.pack.clone(),
                value: value.to_owned(),
            },
        );
        session.place = Some(Place {
            pack: held.pack,
            version: held.version,
            position,
            made: held.made,
        });
    } else {
        let name = shown_prose(held.advance.pack_name().unwrap_or(&held.pack), SHOWN_NAME);
        session.said = vec![Said::plain(value_gone(value, &name))];
    }
    (settings, session)
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_adapters::generator_form::Opening;
    use nkb_core::boundary::{Generator, Limit, Unit};

    /// The packs with no folder imported: the built-in ones.
    fn no_copy() -> crate::imported::Packs {
        crate::imported::Packs::read("")
    }

    /// The texts kept with no folder imported.
    fn built_in(settings: &Settings, session: &Session) -> Kept {
        Kept {
            settings: settings.clone(),
            packs: no_copy(),
            session: session.clone(),
        }
    }
    use crate::fake_field::FakeField;
    use nkb_adapters::BUILT_IN_PACKS;
    use nkb_app::browse_packs::PackEntry;

    const TODAY: Day = Day::from_days_since_1970(20_790);

    fn none() -> Vec<String> {
        Vec::new()
    }

    /// The session one press of "type the value shown" leaves.
    fn typed_once(settings: &Settings) -> Session {
        let field = FakeField::keeping_all();
        Session::read(&crate::press_with(
            (&settings.write(), "", ""),
            "next-value",
            &field,
            ("", ""),
            20_790,
        ))
    }

    fn keys(settings: &Settings, session: &Session, pressed: &[&str]) -> Acted {
        keys_from(settings, session, Finding::default(), pressed)
    }

    /// Where keys pressed one after another leave the window from `finding` on.
    fn keys_from(
        settings: &Settings,
        session: &Session,
        finding: Finding,
        pressed: &[&str],
    ) -> Acted {
        let mut acted = Acted::stays(finding, false);
        for &one in pressed {
            acted = key(
                &built_in(settings, session),
                &acted.finding,
                one,
                &none(),
                TODAY,
            );
        }
        acted
    }

    #[test]
    fn the_browser_names_of_the_six_keys_are_the_windows_and_the_rest_goes_on() {
        let typed = |key: &str| matches!(key_of(key, &none()), Key::Query(_));
        assert_eq!(key_of("ArrowDown", &none()), Key::Down);
        assert_eq!(key_of("ArrowUp", &none()), Key::Up);
        assert_eq!(key_of("ArrowLeft", &none()), Key::Left);
        assert_eq!(key_of("ArrowRight", &none()), Key::Right);
        assert_eq!(key_of("Enter", &none()), Key::Enter);
        assert_eq!(key_of("Escape", &none()), Key::Escape);
        assert!(matches!(
            key_of("Backspace", &none()),
            Key::Query(KeyPress {
                text: BACKSPACE,
                ..
            })
        ));
        for named in ["Tab", "F5", "Dead", "Unidentified", "Shift", "PageDown"] {
            assert_eq!(key_of(named, &none()), Key::Other, "{named}");
        }
        for character in ["a", "A", "z", "0", "@", " ", "ą", "Ä", "日"] {
            assert!(typed(character), "{character}");
        }
        // The paste shortcut is no "v", on any system.
        let settings = Settings::default();
        let session = Session::default();
        for modifier in ["control", "meta"] {
            let pasted = key(
                &built_in(&settings, &session),
                &Finding::default(),
                "v",
                &[modifier.to_owned()],
                TODAY,
            );
            assert!(
                pasted.finding.stance.query.is_empty() && !pasted.taken,
                "{modifier}"
            );
        }
    }

    #[test]
    fn the_finding_text_keeps_where_the_window_stands_and_the_fields_rule() {
        let finding = Finding {
            stance: Stance {
                query: "tab\there".to_owned(),
                open: vec!["whitespace".to_owned(), "unicode-text".to_owned()],
                recent_open: true,
                selected: Some(7),
            },
            field: Some(fifty()),
        };
        assert_eq!(read(&write(&finding)), finding);
        assert_eq!(read(""), Finding::default());
        assert_eq!(read("nkb-finding 9\nquery\tx\n"), Finding::default());
    }

    /// The rule of a field with `maxlength="50"`.
    fn fifty() -> FieldRule {
        FieldRule::Length(Limit::new(Unit::Utf16, None, Some(50)).expect("a limit"))
    }

    /// The row of a generator opens its window with the rule the field declared -
    /// the text of that window is what the choice hands on - and the rows of
    /// the others open theirs with nothing typed.
    #[test]
    fn the_row_of_a_generator_opens_its_window_with_the_fields_rule() {
        let finding = Finding {
            field: Some(fifty()),
            ..Finding::default()
        };
        let settings = Settings::default();
        let session = Session::default();
        // The rows stand first, the length limit at the top: up from the pack
        // in use, past the row that adds packs and the heading of the packs.
        for (up, generator, rule) in [
            (4, Generator::Length, Some(fifty())),
            (3, Generator::Number, None),
            (2, Generator::Date, None),
        ] {
            let mut keys = vec!["ArrowUp"; up];
            keys.push("Enter");
            let acted = keys_from(&settings, &session, finding.clone(), &keys);
            assert!(acted.close && acted.choice.is_none());
            assert_eq!(
                acted.generating,
                Some(generator::opened(Opening { generator, rule }))
            );
            assert!(acted.json().contains("\"generating\":"), "{}", acted.json());
            // The field's rule stays with the window while it is open.
            assert_eq!(acted.finding.field, finding.field);
        }
        // Another key hands on no window.
        let down = key(
            &built_in(&settings, &session),
            &finding,
            "ArrowDown",
            &none(),
            TODAY,
        );
        assert_eq!(down.generating, None);
        assert!(!down.json().contains("generating"));
    }

    /// The row that adds the tester's own packs opens the pack folder window
    /// over this one, which stays where it stands and chooses nothing.
    #[test]
    fn the_row_of_own_packs_opens_the_pack_folder_window_over_this_one() {
        let settings = Settings::default();
        let session = Session::default();
        let acted = keys(&settings, &session, &["ArrowUp", "Enter"]);
        assert!(acted.folder && acted.taken && !acted.close);
        assert!(acted.choice.is_none() && acted.generating.is_none());
        assert!(acted.json().contains("\"folder\":true"), "{}", acted.json());
        let up = keys(&settings, &session, &["ArrowUp"]);
        assert!(!up.folder);
        assert!(up.json().contains("\"folder\":false"), "{}", up.json());
    }

    #[test]
    fn typing_finds_a_value_and_enter_chooses_it_from_another_pack() {
        let settings = Settings::default();
        let session = typed_once(&settings);
        // The first value of the second pack, found by its own id.
        let second = BUILT_IN_PACKS[1].0;
        let wanted = first_value_id(second);
        let mut pressed: Vec<String> = wanted.chars().map(String::from).collect();
        pressed.push("Enter".to_owned());
        let pressed: Vec<&str> = pressed.iter().map(String::as_str).collect();
        let acted = keys(&settings, &session, &pressed);
        assert_eq!(
            acted.choice,
            Some((second.to_owned(), Some(wanted.clone()))),
            "{:?}",
            acted.finding
        );
        assert!(acted.close);

        let (pack, value) = acted.choice.expect("a choice");
        let went = session.last.clone();
        let (settings, left) = choose(
            settings,
            &no_copy(),
            session,
            &pack,
            value.as_deref(),
            TODAY,
        );
        assert_eq!(settings.pack.as_deref(), Some(second));
        assert_eq!(
            settings.recent,
            vec![ValueKey {
                pack: second.to_owned(),
                value: wanted.clone()
            }],
            "the value chosen is the first recent one (D106)"
        );
        assert!(went.is_some());
        assert_eq!(left.last, went, "the value sent last stays (UX-GUI-106)");
        let held =
            held(&settings, no_copy().catalogue(), left.place.as_ref(), TODAY).expect("a pack");
        assert!(matches!(
            held.advance.upcoming(),
            Some(UpcomingValue::Value { key, .. }) if key.value == wanted
        ));
    }

    /// The id of value `index` (from 1) of a built-in pack.
    fn value_id(pack: &str, index: usize) -> String {
        list_packs(no_copy().catalogue(), &TomlPackFormat)
            .expect("the built-in catalogue lists")
            .entries
            .iter()
            .find_map(|entry| match entry {
                PackEntry::Loaded { pack: loaded, .. } if loaded.id == pack => {
                    Some(loaded.values[index - 1].id.clone())
                }
                _ => None,
            })
            .expect("the pack is built in")
    }

    fn first_value_id(pack: &str) -> String {
        value_id(pack, 1)
    }

    /// The id of the value the next press types.
    fn next_id(settings: &Settings, session: &Session) -> Option<String> {
        let held = held(
            settings,
            no_copy().catalogue(),
            session.place.as_ref(),
            TODAY,
        )?;
        match held.advance.upcoming()? {
            UpcomingValue::Value { key, .. } => Some(key.value),
            UpcomingValue::EndOfPack { .. } => None,
        }
    }

    #[test]
    fn a_value_of_the_pack_in_use_keeps_the_last_value_and_moves_the_place() {
        let settings = Settings::default();
        let session = typed_once(&settings);
        let pack = BUILT_IN_PACKS[0].0;
        let third = value_id(pack, 3);
        assert_eq!(next_id(&settings, &session), Some(value_id(pack, 2)));
        let (kept, left) = choose(
            settings.clone(),
            &no_copy(),
            session.clone(),
            pack,
            Some(&third),
            TODAY,
        );
        assert_eq!(
            (&kept.pack, kept.way),
            (&settings.pack, settings.way),
            "the same pack is not remembered again"
        );
        assert_eq!(
            kept.recent,
            vec![ValueKey {
                pack: pack.to_owned(),
                value: third.clone()
            }]
        );
        assert_eq!(left.last, session.last, "the band of the last value stays");
        assert_eq!(next_id(&kept, &left), Some(third));

        // The restart row chooses the pack alone, which notes no value.
        let (restarted, _) = choose(
            settings.clone(),
            &no_copy(),
            session.clone(),
            pack,
            None,
            TODAY,
        );
        assert!(restarted.recent.is_empty());

        // A value the pack does not hold moves nothing, is said and is not
        // noted.
        let (unnoted, refused) = choose(
            settings,
            &no_copy(),
            session.clone(),
            pack,
            Some("no-such-value"),
            TODAY,
        );
        assert!(unnoted.recent.is_empty());
        assert_eq!(refused.place, session.place);
        assert_eq!(refused.said.len(), 1);
        assert!(refused.said[0].text.contains("no-such-value"));
    }

    #[test]
    fn escape_closes_and_enter_on_the_pack_in_use_only_closes() {
        let settings = Settings::default();
        let session = Session::default();
        let escaped = keys(&settings, &session, &["Escape"]);
        assert!(escaped.close && escaped.choice.is_none() && escaped.taken);
        // The window opens on the pack in use, where Enter changes nothing.
        let entered = keys(&settings, &session, &["Enter"]);
        assert!(entered.close && entered.choice.is_none());
        // Tab is the browser's.
        let tab = keys(&settings, &session, &["Tab"]);
        assert!(!tab.taken && !tab.close);
    }

    #[test]
    fn the_model_names_the_window_its_rows_and_the_selected_one() {
        let model = model(
            &built_in(&Settings::default(), &Session::default()),
            &Finding::default(),
            &Shortcuts::from(&["restart-pack".to_owned()], &["Alt+Shift+0".to_owned()]),
            TODAY,
        );
        assert!(model.contains("\"heading\":\"Find a value\""), "{model}");
        assert_eq!(
            model.matches("\"kind\":\"generator\"").count(),
            Generator::ALL.len(),
            "the panel offers every generator, as the program's window does"
        );
        assert_eq!(model.matches("\"selected\":true").count(), 1);
        assert!(model.contains("\"kind\":\"pack\""));
        assert!(
            !model.contains("\"kind\":\"fold\""),
            "no recent values, no fold"
        );
    }

    #[test]
    fn the_recent_values_fold_above_the_packs_and_open_on_a_click() {
        let pack = BUILT_IN_PACKS[1].0;
        let settings = Settings {
            recent: vec![
                ValueKey {
                    pack: pack.to_owned(),
                    value: first_value_id(pack),
                },
                // A value the extension no longer carries is left out.
                ValueKey {
                    pack: pack.to_owned(),
                    value: "no-such-value".to_owned(),
                },
            ],
            ..Settings::default()
        };
        let shortcuts = Shortcuts::from(&[], &[]);
        let draw = |finding: &Finding| {
            model(
                &built_in(&settings, &Session::default()),
                finding,
                &shortcuts,
                TODAY,
            )
        };
        let folded = draw(&Finding::default());
        assert_eq!(folded.matches("\"kind\":\"fold\"").count(), 1, "{folded}");
        assert!(folded.contains("\"fold\":false"), "{folded}");
        let fold = picker(
            &built_in(&settings, &Session::default()),
            &Finding::default(),
            TODAY,
        )
        .rows()
        .iter()
        .position(|row| row.kind == RowKind::Fold)
        .expect("the fold row");
        let opened = toggle(
            &built_in(&settings, &Session::default()),
            &Finding::default(),
            fold,
            TODAY,
        );
        assert!(opened.stance.recent_open);
        let open = draw(&opened);
        assert!(open.contains("\"fold\":true"), "{open}");
        assert_eq!(
            open.matches("\"kind\":\"value\"").count(),
            folded.matches("\"kind\":\"value\"").count() + 1,
            "one recent value the extension carries"
        );
    }
}
