//! The side panel as a model for its view, built from what the extension
//! keeps: the pack and its place, the value that went out last and what the
//! last press said. The same words as the palette's where it has them, and
//! the browser's own from `nkb_adapters::i18n::browser`.

use nkb_adapters::i18n::browser::{
    BrowserLabel, browser_label, menus_taken, next_end_heading, next_heading, no_value_yet,
    pack_gone, previous_line, repeat_line,
};
use nkb_adapters::i18n::{
    PaletteLabel, back_action, back_to, counter, label, limit_side, pair_half, preview_line,
    skip_action, skip_to,
};
use nkb_app::advance_sequence::{AdvanceSequence, UpcomingValue};
use nkb_core::calendar::Day;
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::text::{SHOWN_EXPLANATION, SHOWN_NAME, shown_prose};

use crate::firefox_keys::Browser;
use crate::imported::Packs;
use crate::model::{
    Button, Choice, Fold, Last, Model, Next, NextValue, Pill, Report, Said, TakenKeys, Tone, pieces,
};
use crate::press::held;
use crate::state::{LastSent, Session, Settings, Way};

/// The shortcut the browser gives each action, as it writes it.
pub struct Shortcuts {
    works: Vec<(HotkeyAction, String)>,
    /// The commands whose shortcut opens a menu of the browser, by the names
    /// the browser has them under, and those shortcuts.
    taken: Vec<(String, String)>,
    /// The program's shortcut for the next value, where the browser may have
    /// one of its own on the same keys.
    browsers_own: Option<String>,
}

impl Shortcuts {
    /// From the browser's list of the extension's commands: their names and
    /// their shortcuts, side by side, an empty shortcut for one not set. A
    /// name this version does not know is passed over.
    pub fn from(names: &[String], shortcuts: &[String]) -> Self {
        Self {
            works: names
                .iter()
                .zip(shortcuts)
                .filter(|(_, shortcut)| !shortcut.is_empty())
                .filter_map(|(name, shortcut)| {
                    Some((HotkeyAction::from_id(name)?, shortcut.clone()))
                })
                .collect(),
            taken: Vec::new(),
            browsers_own: None,
        }
    }

    /// The same list in `browser`, where a shortcut that opens a
    /// menu does not work, whatever the browser's list says: no sentence of
    /// the panel names it as one that types.
    pub fn on(browser: &Browser, names: &[String], shortcuts: &[String]) -> Self {
        let mut works = shortcuts.to_vec();
        let mut taken = Vec::new();
        for (name, shortcut) in names.iter().zip(&mut works) {
            if browser.opens_menu(shortcut) {
                taken.push((name.clone(), std::mem::take(shortcut)));
            }
        }
        Self {
            taken,
            browsers_own: browser.browsers_own(HotkeyAction::NextValue),
            ..Self::from(names, &works)
        }
    }

    pub(crate) fn of(&self, action: HotkeyAction) -> Option<&str> {
        self.works
            .iter()
            .find(|(bound, _)| *bound == action)
            .map(|(_, shortcut)| shortcut.as_str())
    }
}

/// What the panel holds for as long as it is open: the folds the tester
/// opened, and the Copy button that copied a moment ago, by what it does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PanelState {
    pub last: bool,
    pub report: bool,
    pub copied: Option<&'static str>,
}

/// The whole panel, but for the list of shortcuts, which is the browser's.
pub fn model(
    settings: &Settings,
    packs: &Packs,
    session: &Session,
    shortcuts: &Shortcuts,
    state: PanelState,
    today: Day,
) -> Model {
    let held = held(settings, packs.catalogue(), session.place.as_ref(), today);
    let advance = held.as_ref().map(|held| &held.advance);
    let mut said: Vec<Said> = held
        .as_ref()
        .and_then(|held| held.gone.as_ref())
        .map(|(gone, broken)| Said::plain(pack_gone(gone, *broken)))
        .into_iter()
        .collect();
    said.extend(session.said.iter().cloned());
    let counted = advance.and_then(AdvanceSequence::counter);
    let mut model = Model {
        title: advance
            .and_then(AdvanceSequence::pack_name)
            .map(|name| shown_prose(name, SHOWN_NAME))
            .unwrap_or_default(),
        counter: counted
            .map(|(done, total)| counter(done, total))
            .unwrap_or_default(),
        // What the counter counts, with the counter and only with it
        // (`UX-GUI-103`).
        counter_word: counted
            .map(|_| label(PaletteLabel::CounterWord).to_owned())
            .unwrap_or_default(),
        next: advance.and_then(|advance| next_band(advance, shortcuts)),
        last: last_band(session.last.as_ref(), shortcuts, state),
        choices: vec![way_choice(settings.way)],
        taken: taken_keys(shortcuts),
        said,
    };
    if let Some(does) = state.copied {
        mark_copied(&mut model, does);
    }
    model
}

/// The shortcuts a menu of the browser takes, and the sentence about them.
fn taken_keys(shortcuts: &Shortcuts) -> Option<TakenKeys> {
    let (actions, keys): (Vec<_>, Vec<_>) = shortcuts.taken.iter().cloned().unzip();
    (!actions.is_empty()).then(|| TakenKeys {
        said: menus_taken(&keys),
        actions,
    })
}

/// Puts the palette's word for a copy that worked on the Copy button `does`
/// names, for the moment the panel shows it.
fn mark_copied(model: &mut Model, does: &str) {
    let buttons = [
        model
            .next
            .as_mut()
            .and_then(|next| next.value.as_mut())
            .map(|value| &mut value.copy),
        model.last.copy.as_mut(),
        model.last.report.as_mut().map(|report| &mut report.copy),
    ];
    for button in buttons
        .into_iter()
        .flatten()
        .filter(|button| button.does == does)
    {
        button.done = Some(label(PaletteLabel::Copied).to_owned());
    }
}

/// The band of the value the next press types, or of the end of the pack.
fn next_band(advance: &AdvanceSequence, shortcuts: &Shortcuts) -> Option<Next> {
    let sequence = advance.sequence();
    let typing = shortcuts.of(HotkeyAction::NextValue);
    let (heading, value) = match advance.upcoming()? {
        UpcomingValue::EndOfPack { total } => (next_end_heading(total, typing), None),
        UpcomingValue::Value {
            index,
            total,
            key,
            name,
            preview,
            offensive,
            breaks,
            halves,
            within,
        } => {
            let mut pills = Vec::new();
            if offensive {
                pills.push(Pill::new(label(PaletteLabel::Offensive), Tone::Risk));
            }
            pills.extend(within.map(|within| Pill::new(limit_side(within), Tone::Plain)));
            pills.extend(
                halves
                    .iter()
                    .map(|half| Pill::new(pair_half(*half), Tone::Plain)),
            );
            let (line, elided) = preview_line(&preview);
            let mut copy = Button::new(
                label(PaletteLabel::Copy),
                "copy-next",
                label(PaletteLabel::CopyNext),
            );
            copy.value = Some(format!("{}/{}", key.pack, key.value));
            let value = NextValue {
                name: shown_prose(&name, SHOWN_NAME),
                pills,
                copy,
                preview: pieces(&line),
                facts: [elided]
                    .into_iter()
                    .filter(|fact| !fact.is_empty())
                    .collect(),
                breaks: breaks
                    .as_deref()
                    .map(|breaks| shown_prose(breaks, SHOWN_EXPLANATION))
                    .unwrap_or_default(),
            };
            (next_heading(index, total, typing), Some(value))
        }
    };
    // The core says what each shortcut would type, at the end of a pack too,
    // and a shortcut the tester has not set gets no line.
    let lines = [
        sequence
            .previous_index()
            .zip(shortcuts.of(HotkeyAction::PreviousValue))
            .map(|(index, shortcut)| previous_line(index, shortcut)),
        sequence
            .repeat_index()
            .zip(shortcuts.of(HotkeyAction::RepeatLast))
            .map(|(index, shortcut)| repeat_line(index, shortcut)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let (back, skip) = sequence.arrow_targets();
    Some(Next {
        heading,
        back: arrow(
            back.map(back_to),
            HotkeyAction::BackOneValue,
            "back",
            &back_action(back),
            sequence.steps_back(),
        ),
        // Skip moves at every place of a pack: from its last value to its end,
        // and from its end to its first value.
        skip: arrow(
            skip.map(skip_to),
            HotkeyAction::SkipValue,
            "skip",
            &skip_action(skip),
            true,
        ),
        value,
        lines,
    })
}

/// An arrow that walks the pack without typing: it carries the number of the
/// value it steps to, and none where it steps to the end of the pack. A click
/// does what the shortcut of `action` does, and `said` says so, naming the
/// value: the panel shows it on hover and as the arrow's name, because the
/// number alone did not say back to where (`UX-GUI-103`).
fn arrow(
    number: Option<String>,
    action: HotkeyAction,
    way: &'static str,
    said: &str,
    enabled: bool,
) -> Button {
    let mut button = Button::new(&number.unwrap_or_default(), action.id(), said);
    button.arrow = Some(way);
    button.enabled = enabled;
    button
}

/// The band of the value that went out last, folded as the tester left it.
fn last_band(last: Option<&LastSent>, shortcuts: &Shortcuts, state: PanelState) -> Last {
    let fold = Fold {
        label: label(PaletteLabel::LastSent).to_owned(),
        open: state.last,
        does: "fold-last",
        action: label(PaletteLabel::LastSentAction).to_owned(),
    };
    let types = shortcuts.of(HotkeyAction::NextValue);
    Last {
        fold,
        empty: no_value_yet(types, shortcuts.browsers_own.as_deref()),
        // The sentence asks for the shortcut where there is none, and the
        // panel puts the way to set one under it (`UX-GUI-107`).
        asks: types.is_none(),
        // The reference rides with the button, so a copy that finds the value
        // gone names it, as the palette's does (`Message::CopyGone`).
        copy: last.map(|last| {
            let mut copy = Button::new(
                label(PaletteLabel::Copy),
                "copy-last",
                label(PaletteLabel::CopyLast),
            );
            copy.value = Some(last.reference.clone());
            copy
        }),
        value: last.map(|last| last.shown.clone()),
        report: last.map(|last| Report {
            fold: Fold {
                label: label(PaletteLabel::ReportBlock).to_owned(),
                open: state.report,
                does: "fold-report",
                action: label(PaletteLabel::ReportBlockAction).to_owned(),
            },
            copy: Button::new(
                label(PaletteLabel::Copy),
                "copy-report",
                label(PaletteLabel::CopyReport),
            ),
            text: last.report.clone(),
        }),
    }
}

/// The choice of how each value meets what the field holds.
fn way_choice(way: Way) -> Choice {
    let option = |label_text: &str, way: Way, action: BrowserLabel| {
        let mut button = Button::new(label_text, "way", browser_label(action));
        button.value = Some(way.word().to_owned());
        button
    };
    Choice {
        label: label(PaletteLabel::EachValue).to_owned(),
        options: vec![
            option(
                browser_label(BrowserLabel::ReplaceField),
                Way::Replace,
                BrowserLabel::ReplaceFieldAction,
            ),
            option(
                label(PaletteLabel::InsertAtCursor),
                Way::Insert,
                BrowserLabel::InsertAtCursorAction,
            ),
        ],
        chosen: match way {
            Way::Replace => 0,
            Way::Insert => 1,
        },
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    /// The packs with no folder imported: the built-in ones.
    fn no_copy() -> crate::imported::Packs {
        crate::imported::Packs::read("")
    }
    use crate::state::Place;
    use nkb_core::sequence::Position;

    const TODAY: Day = Day::from_days_since_1970(20_790);

    fn browser_shortcuts() -> Shortcuts {
        let names = [
            "next-value",
            "previous-value",
            "repeat-last",
            "copy-report",
            "unknown",
        ];
        let shortcuts = [
            "Alt+Shift+N",
            "Alt+Shift+P",
            "",
            "Alt+Shift+B",
            "Alt+Shift+Q",
        ];
        Shortcuts::from(&names.map(str::to_owned), &shortcuts.map(str::to_owned))
    }

    /// A shortcut a menu takes is named in the warning and nowhere else: the
    /// heading does not say it types, though the browser lists it as set.
    #[test]
    fn a_shortcut_that_opens_a_menu_is_said_and_never_named_as_one_that_types() {
        let on = |language: &str, kind: &str| {
            let browser = Browser::read(&[kind, "linux", language].map(str::to_owned));
            let shortcuts = Shortcuts::on(
                &browser,
                &["next-value", "repeat-last"].map(str::to_owned),
                &["Alt+Shift+N", "Alt+Shift+R"].map(str::to_owned),
            );
            model(
                &settings(),
                &no_copy(),
                &Session::default(),
                &shortcuts,
                PanelState::default(),
                TODAY,
            )
        };
        let polish = on("pl", "firefox");
        let taken = polish.taken.expect("a warning");
        assert_eq!(taken.actions, ["next-value"]);
        assert!(
            taken.said.starts_with("Alt+Shift+N opens a menu"),
            "{}",
            taken.said
        );
        assert!(polish.last.asks);
        let heading = polish.next.expect("a band").heading;
        assert!(!heading.contains("Alt+Shift+N"), "{heading}");
        for works in [on("en-US", "firefox"), on("pl", "chromium")] {
            assert_eq!(works.taken, None);
            assert!(
                works
                    .next
                    .expect("a band")
                    .heading
                    .starts_with("Alt+Shift+N")
            );
        }
    }

    #[test]
    fn chrome_says_whose_the_shortcut_is_until_it_is_set() {
        let empty = |kind: &str| {
            let browser = Browser::read(&[kind, "win", "en-US"].map(str::to_owned));
            last_band(
                None,
                &Shortcuts::on(&browser, &[], &[]),
                PanelState::default(),
            )
            .empty
        };
        assert!(empty("chromium").contains("Alt+Shift+N is a shortcut of the browser itself"));
        assert!(!empty("firefox").contains("Alt+Shift+N"));
    }

    fn at(position: Position) -> Session {
        Session {
            place: Some(Place {
                pack: "whitespace".to_owned(),
                version: "1.0".to_owned(),
                position,
                made: None,
            }),
            ..Session::default()
        }
    }

    fn settings() -> Settings {
        Settings {
            pack: Some("whitespace".to_owned()),
            way: Way::Insert,
            ..Settings::default()
        }
    }

    /// How many values the pack of [`settings`] holds.
    fn total() -> usize {
        held(&settings(), no_copy().catalogue(), None, TODAY)
            .and_then(|held| held.advance.counter())
            .map(|(_, total)| total)
            .expect("a built-in pack")
    }

    #[test]
    fn the_panel_names_the_pack_its_place_and_the_value_next() {
        let model = model(
            &settings(),
            &no_copy(),
            &at(Position::Running {
                done: 2,
                total: total(),
            }),
            &browser_shortcuts(),
            PanelState::default(),
            TODAY,
        );
        let total = total();
        assert_eq!(model.title, "Whitespace");
        assert_eq!(model.counter, format!("2 / {total}"));
        assert_eq!(model.counter_word, "done");
        let next = model.next.expect("a next value");
        assert_eq!(
            next.heading,
            format!("Alt+Shift+N types: value 3 of {total}")
        );
        assert_eq!(
            (next.back.label.as_str(), next.skip.label.as_str()),
            ("2", "4")
        );
        assert!(next.back.enabled);
        // Each arrow says what a click does, naming the value (`UX-GUI-103`).
        assert_eq!(
            (next.back.action.as_deref(), next.skip.action.as_deref()),
            (
                Some("Back to value 2, without typing it"),
                Some("Skip to value 4, without typing it")
            )
        );
        // A click on an arrow does what the shortcut of its action does.
        assert_eq!(
            (next.back.does, next.skip.does),
            ("back-one-value", "skip-value")
        );
        // The repeat shortcut is not set, so its line is not there.
        assert_eq!(next.lines, ["Alt+Shift+P goes back and types value 1"]);
        let value = next.value.expect("a value");
        assert_eq!(value.name, "A single space");
        assert_eq!(value.copy.value.as_deref(), Some("whitespace/space-only"));
        assert_eq!(model.choices[0].chosen, 1);
        assert!(model.said.is_empty());
    }

    #[test]
    fn at_the_end_of_a_pack_the_band_says_so_and_holds_no_value() {
        let fresh = model(
            &settings(),
            &no_copy(),
            &Session::default(),
            &browser_shortcuts(),
            PanelState::default(),
            TODAY,
        );
        let total = total();
        let end = model(
            &settings(),
            &no_copy(),
            &at(Position::Exhausted {
                total,
                warned: false,
            }),
            &Shortcuts::from(&[], &[]),
            PanelState::default(),
            TODAY,
        );
        let next = end.next.expect("a band");
        assert_eq!(
            next.heading,
            format!("Next to type: end of pack ({total}/{total})")
        );
        assert!(next.value.is_none());
        assert_eq!(next.skip.label, "1");
        assert_eq!(next.back.label, total.to_string());
        assert!(next.lines.is_empty(), "no shortcut set, nothing to name");
        // With its shortcuts set, the band at the end still says what stepping
        // back and repeating type: the pack's last two values.
        let set = Shortcuts::from(
            &["previous-value", "repeat-last"].map(str::to_owned),
            &["Alt+Shift+P", "Alt+Shift+R"].map(str::to_owned),
        );
        let end_set = model(
            &settings(),
            &no_copy(),
            &at(Position::Exhausted {
                total,
                warned: false,
            }),
            &set,
            PanelState::default(),
            TODAY,
        );
        assert_eq!(
            end_set.next.expect("a band").lines,
            [
                format!("Alt+Shift+P goes back and types value {}", total - 1),
                format!("Alt+Shift+R types value {total} again"),
            ]
        );
        // A fresh pack cannot step back, and says how to type its first value.
        let fresh_next = fresh.next.expect("a band");
        assert!(!fresh_next.back.enabled);
        assert_eq!(
            fresh.last.empty,
            "Nothing sent yet. Put the cursor in any field and press Alt+Shift+N."
        );
        assert!(!fresh.last.asks, "the shortcut is set, nothing to ask");
        // At the end of the pack the forward arrow steps to its first value,
        // and its tip says so.
        assert_eq!(
            next.skip.action.as_deref(),
            Some("Skip to value 1, without typing it")
        );
        // With no shortcut that types a value, the sentence asks for one and
        // the panel puts the way to set it under it (`UX-GUI-107`).
        assert!(end.last.asks);
        assert!(fresh.last.value.is_none() && fresh.last.report.is_none());
    }

    #[test]
    fn a_remembered_pack_that_is_gone_is_said_on_top() {
        let gone = Settings {
            pack: Some("no-such-pack".to_owned()),
            way: Way::Replace,
            ..Settings::default()
        };
        let session = Session {
            said: vec![Said::plain("last".to_owned())],
            ..Session::default()
        };
        let model = model(
            &gone,
            &no_copy(),
            &session,
            &browser_shortcuts(),
            PanelState::default(),
            TODAY,
        );
        assert_eq!(model.said.len(), 2);
        assert!(
            model.said[0].text.contains("\"no-such-pack\""),
            "{:?}",
            model.said
        );
        assert_eq!(model.said[1].text, "last");
        assert_eq!(model.choices[0].chosen, 0);
    }

    #[test]
    fn the_model_is_json_the_view_reads() {
        let model = model(
            &settings(),
            &no_copy(),
            &at(Position::Ready { total: 1 }),
            &browser_shortcuts(),
            PanelState {
                last: true,
                copied: Some("copy-next"),
                ..PanelState::default()
            },
            TODAY,
        );
        let json = model.json();
        for member in [
            r#""title":"Whitespace""#,
            r#""does":"open-packs","action":"Find a value""#,
            r#""keys":null"#,
            r#""links":[{"label":"GitHub","does":"open-page""#,
            r#""fold":{"label":"Last sent","open":true"#,
            r#""does":"way","value":"insert""#,
            // The Copy of the next value copied a moment ago.
            r#""action":"Copy the next value","done":"Copied""#,
        ] {
            assert!(json.contains(member), "{member} not in {json}");
        }
    }
}
