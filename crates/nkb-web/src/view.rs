//! The side panel as a model for its view, built from what the extension
//! keeps: the pack and its place, the value that went out last and what the
//! last press said. The same words as the palette's where it has them, and
//! the browser's own from `nkb_adapters::i18n::browser`.

use nkb_adapters::i18n::browser::{
    BrowserLabel, browser_label, next_end_heading, next_heading, no_value_yet, pack_gone,
    previous_line, repeat_line,
};
use nkb_adapters::i18n::{
    PaletteLabel, back_action, back_to, counter, label, limit_side, pair_half, preview_line,
    skip_action, skip_to,
};
use nkb_app::advance_sequence::{AdvanceSequence, UpcomingValue};
use nkb_core::calendar::Day;
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::text::{SHOWN_EXPLANATION, SHOWN_NAME, shown_prose};

use crate::imported::Packs;
use crate::model::{
    Button, Choice, Fold, Last, Model, Next, NextValue, Pill, Report, Said, Tone, pieces,
};
use crate::press::held;
use crate::state::{LastSent, Session, Settings, Way};

/// The shortcut the browser gives each action, as it writes it.
pub struct Shortcuts(Vec<(HotkeyAction, String)>);

impl Shortcuts {
    /// From the browser's list of the extension's commands: their names and
    /// their shortcuts, side by side, an empty shortcut for one not set. A
    /// name this version does not know is passed over.
    pub fn from(names: &[String], shortcuts: &[String]) -> Self {
        Self(
            names
                .iter()
                .zip(shortcuts)
                .filter(|(_, shortcut)| !shortcut.is_empty())
                .filter_map(|(name, shortcut)| {
                    Some((HotkeyAction::from_id(name)?, shortcut.clone()))
                })
                .collect(),
        )
    }

    pub(crate) fn of(&self, action: HotkeyAction) -> Option<&str> {
        self.0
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
        said,
    };
    if let Some(does) = state.copied {
        mark_copied(&mut model, does);
    }
    model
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
        empty: no_value_yet(types),
        // The sentence asks for the shortcut where there is none, and the
        // panel puts the way to set one under it (`UX-GUI-107`).
        asks: types.is_none(),
        copy: last.map(|_| {
            Button::new(
                label(PaletteLabel::Copy),
                "copy-last",
                label(PaletteLabel::CopyLast),
            )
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
            r#""fold":{"label":"Last sent","open":true"#,
            r#""does":"way","value":"insert""#,
            // The Copy of the next value copied a moment ago.
            r#""action":"Copy the next value","done":"Copied""#,
        ] {
            assert!(json.contains(member), "{member} not in {json}");
        }
    }
}
