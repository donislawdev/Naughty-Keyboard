//! What the tests of the palette's worker share: a palette on a headless
//! platform, sample values, a settings store that keeps every save, a registrar
//! that answers what the test dictates, and a worker built over them. Compiled
//! for tests only: `live.rs` declares the module under `cfg(test)`. The worker
//! itself is built in the tests of `live.rs`, beside the ports of `drive`.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use nkb_adapters::i18n::{self, PaletteLabel};
use nkb_adapters::{BuiltInCatalogue, TomlPackFormat};
use nkb_app::advance_sequence::{Message, Sent};
use nkb_app::ports::{
    HotkeyRegistrar, LiveShortcuts, SaveError, SettingChange, SettingsLoad, SettingsStore,
    ShortcutRegistration, ShortcutsUnavailable, Wait,
};
use nkb_app::{AdvanceSequence, KeptSettings, Outcome, UpcomingValue, ValueFacts, ValueKey};
use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};
use nkb_core::preview::ValuePreview;
use nkb_core::report::{Arrival, ControlKind, Target};
use nkb_core::sequence::{Delivery, Position, Sequence};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PlatformError, WindowAdapter};

use super::command::Command;
use super::folders::Folders;
use super::in_use::next_id;
use super::memory::Memory;
pub(super) use super::tests::with_worker;
use crate::Palette;
use crate::focus::Standing;

/// No standing sentence: the ordinary case, and the one the field-by-field
/// test is about.
pub(super) fn quiet() -> Standing {
    crate::focus::standing()
}

struct Headless {
    window: Rc<MinimalSoftwareWindow>,
}

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }
}

/// A palette on the headless platform. Slint keeps the platform per THREAD
/// and each test runs on a thread of its own, so the platform goes in on
/// the first call on each. Until 2026-10-10 a global `Once` put it on one
/// thread only: the others fell to the system's backend, and the second of
/// them failed to build a palette - measured when two more tests came in.
pub(crate) fn a_palette() -> Palette {
    thread_local! {
        static INSTALLED: Cell<bool> = const { Cell::new(false) };
    }
    if !INSTALLED.get() {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(Headless { window }))
            .expect("no other platform may be installed on this thread");
        INSTALLED.set(true);
    }
    Palette::new().expect("the palette must build")
}

/// The value after the one that went out, with its own name, reference and
/// preview, so the next band cannot borrow a line from the value band and
/// still pass.
pub(super) fn an_upcoming() -> UpcomingValue {
    UpcomingValue::Value {
        index: 8,
        total: 34,
        key: ValueKey {
            pack: "unicode-text".to_owned(),
            value: "trailing-nbsp".to_owned(),
        },
        name: "Trailing no-break space".to_owned(),
        preview: ValuePreview::Text(nkb_core::preview::preview("Kowalski\u{A0}")),
        offensive: true,
        breaks: Some("A trailing no-break space survives most trimming.".into()),
        halves: Vec::new(),
        side: None,
    }
}

pub(super) fn a_sent() -> Sent {
    Sent {
        key: ValueKey {
            pack: String::from("unicode-text"),
            value: String::from("zero-width"),
        },
        facts: ValueFacts {
            reference: String::from("unicode-text/zero-width"),
            name: String::from("Three zero-width spaces"),
            // Seven, not four. The zero width space is its own cluster,
            // which is the correction `OBS-105` made to the specification
            // itself.
            graphemes: 7,
            code_points: 7,
            bytes: 13,
            warnings: 2,
            // The example from `ux-spec.md` 2, so the field-by-field test
            // below checks the same value the document draws.
            preview: ValuePreview::Text(nkb_core::preview::preview("ab\u{200B}\u{200B}\u{200B}cd")),
            shape: nkb_core::preview::shape("ab\u{200B}\u{200B}\u{200B}cd"),
        },
        breaks: Some("Length checks count what nobody sees.".into()),
        utf16_units: 7,
        offensive: true,
        cleared: true,
        arrival: Arrival::Whole,
        target: Some(Target {
            program: Some(String::from("notepad.exe")),
            field: ControlKind::TextField,
        }),
        report: Some(String::from("Value:    unicode-text/zero-width @ pack 1.0")),
        side: None,
    }
}

/// A value carrying `text`, with the preview and shape the product builds.
pub(super) fn sent_of(text: &str) -> Sent {
    let base = a_sent();
    Sent {
        facts: ValueFacts {
            preview: ValuePreview::Text(nkb_core::preview::preview(text)),
            shape: nkb_core::preview::shape(text),
            ..base.facts
        },
        ..base
    }
}

/// A value with no marker of its own, for the tests that add exactly one.
pub(super) fn quiet_sent() -> Sent {
    let base = a_sent();
    Sent {
        facts: ValueFacts {
            warnings: 0,
            ..base.facts
        },
        offensive: false,
        cleared: false,
        ..base
    }
}

pub(super) fn an_outcome(sent: Option<Sent>, messages: Vec<Message>) -> Outcome {
    Outcome {
        sequence: Sequence {
            position: Position::Running { done: 7, total: 34 },
            delivery: Delivery::Direct,
        },
        sent,
        messages,
        attempted_send: true,
        clipboard_for_window: false,
        upcoming: Some(an_upcoming()),
    }
}

/// A sequence on a pack that ships, the way the palette opens one.
pub(super) fn on(pack: &str) -> AdvanceSequence {
    let mut sequence = AdvanceSequence::new(Box::new(nkb_adapters::SystemClock));
    sequence
        .choose_pack(&BuiltInCatalogue::new(), &TomlPackFormat, pack)
        .expect("a shipped pack opens");
    sequence
}

/// What the main window asks for as a person chooses the first value of `pack`.
pub(super) fn choosing(pack: &str) -> Command {
    let first = next_id(on(pack).upcoming().as_ref());
    Command::ChooseValue {
        pack: pack.to_owned(),
        value: first.expect("a pack opens on its first value"),
    }
}

/// A settings store that keeps every save and fails when told to.
pub(super) struct Remembered {
    pub(super) saved: RefCell<Vec<SettingChange>>,
    fail: bool,
}

impl SettingsStore for Remembered {
    fn load(&self) -> SettingsLoad {
        SettingsLoad::Absent
    }
    fn save_first(&self, change: &SettingChange) -> Result<bool, SaveError> {
        self.saved.borrow_mut().push(change.clone());
        if self.fail {
            Err(SaveError::Unwritable)
        } else {
            Ok(true)
        }
    }
}

pub(super) fn a_store(fail: bool) -> Remembered {
    Remembered {
        saved: RefCell::new(Vec::new()),
        fail,
    }
}

/// The settings of one run, over `store`.
pub(super) fn memory_over(store: &Remembered) -> Memory<'_> {
    let (kept, _) = KeptSettings::open(store);
    Memory {
        kept: RefCell::new(kept),
        store,
        file: String::from("f"),
        bindings: Cell::new(nkb_adapters::default_bindings()),
        folders: Folders::new(nkb_adapters::PackFolders::none()),
    }
}

pub(super) fn value_key(pack: &str, value: &str) -> ValueKey {
    ValueKey {
        pack: pack.to_owned(),
        value: value.to_owned(),
    }
}

pub(super) fn chord(text: &str) -> HotkeyChord {
    HotkeyChord::parse(text).unwrap_or_else(|error| panic!("{text}: {error:?}"))
}

pub(super) fn no_layout(_: HotkeyChord) -> Option<char> {
    None
}

/// A registrar standing in for the system: a chord in `taken` is held by
/// another program, and `unavailable` answers that nothing can be
/// registered at all. It keeps every set it was asked for and counts the
/// handles alive - how many were alive when each set was asked for, too.
#[derive(Default)]
pub(super) struct Registrar {
    pub(super) taken: RefCell<Vec<HotkeyChord>>,
    pub(super) unavailable: Cell<bool>,
    pub(super) asked: RefCell<Vec<Vec<(HotkeyAction, HotkeyChord)>>>,
    pub(super) alive_when_asked: RefCell<Vec<usize>>,
    alive: Arc<AtomicUsize>,
}

impl Registrar {
    pub(super) fn alive(&self) -> usize {
        self.alive.load(Ordering::SeqCst)
    }
    pub(super) fn last_asked(&self) -> Vec<(HotkeyAction, HotkeyChord)> {
        self.asked.borrow().last().cloned().unwrap_or_default()
    }
}

struct Held {
    outcomes: Vec<(HotkeyAction, ShortcutRegistration)>,
    alive: Arc<AtomicUsize>,
}

impl Drop for Held {
    fn drop(&mut self) {
        self.alive.fetch_sub(1, Ordering::SeqCst);
    }
}

impl LiveShortcuts for Held {
    fn outcomes(&self) -> &[(HotkeyAction, ShortcutRegistration)] {
        &self.outcomes
    }
    fn next(&self, _: Duration) -> Wait {
        Wait::Nothing
    }
}

impl HotkeyRegistrar for Registrar {
    fn register(
        &self,
        bindings: &[(HotkeyAction, HotkeyChord)],
    ) -> Result<Box<dyn LiveShortcuts + Send>, ShortcutsUnavailable> {
        self.asked.borrow_mut().push(bindings.to_vec());
        self.alive_when_asked.borrow_mut().push(self.alive());
        if self.unavailable.get() {
            return Err(ShortcutsUnavailable::CouldNotStart);
        }
        self.alive.fetch_add(1, Ordering::SeqCst);
        let taken = self.taken.borrow();
        Ok(Box::new(Held {
            outcomes: bindings
                .iter()
                .map(|(action, chord)| {
                    let outcome = if taken.contains(chord) {
                        ShortcutRegistration::Taken
                    } else {
                        ShortcutRegistration::Registered
                    };
                    (*action, outcome)
                })
                .collect(),
            alive: Arc::clone(&self.alive),
        }))
    }
}

pub(super) fn paused_line() -> String {
    i18n::label(PaletteLabel::ShortcutsPaused).to_owned()
}
