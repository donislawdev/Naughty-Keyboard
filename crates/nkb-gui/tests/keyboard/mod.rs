//! The keyboard of the window tests: a stand-in for the system's that records what
//! a window asked of it, and keys pressed into a window. No key reaches the
//! system and no focus moves.
//!
//! Lives in a subdirectory so that Cargo treats it as a module rather than as a
//! test binary of its own, like `offscreen`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nkb_adapters::ChordHeld;
use nkb_adapters::shortcuts_page::ChangedIn;
use nkb_gui::keyboard::Keyboard;
use nkb_gui::window_keys::SystemKeys;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, SharedString};

/// What the keyboard was asked, and what it answers when a test tells it to
/// fail.
#[derive(Default)]
pub struct Recorded {
    /// The questions, in order. A test that watches something else in the same
    /// order writes it here too.
    pub calls: RefCell<Vec<&'static str>>,
    pub take_fails: RefCell<bool>,
    /// A window of ours has the keyboard when it is remembered.
    pub from_ours: RefCell<bool>,
    pub give_back_fails: RefCell<bool>,
    /// The keyboard goes back only with the window, as on `XWayland`.
    pub by_hiding: RefCell<bool>,
    /// Whether the window was still shown at each give-back. The order is
    /// measured (`slint.md` 2.30): once hidden, the system has already given
    /// the foreground to somebody, and ours is no longer ours to give.
    pub shown_at_give_back: RefCell<Vec<bool>>,
    pub window_shown: RefCell<Option<Box<dyn Fn() -> bool>>>,
}

impl Recorded {
    /// The questions since the last time this was asked.
    pub fn taken(&self) -> Vec<&'static str> {
        std::mem::take(&mut *self.calls.borrow_mut())
    }

    fn note(&self, call: &'static str) {
        self.calls.borrow_mut().push(call);
    }
}

/// The stand-in a window is given. The default one is always there and nobody
/// reads its record.
#[derive(Default)]
pub struct StandIn(pub Rc<Recorded>);

impl Keyboard for StandIn {
    fn remember(&self) {
        self.0.note("remember");
    }

    fn remembers_a_field(&self) -> bool {
        !*self.0.from_ours.borrow()
    }

    fn take(&self, _window: Option<u64>) -> Result<(), String> {
        self.0.note("take");
        if *self.0.take_fails.borrow() {
            return Err(String::from("kept elsewhere"));
        }
        Ok(())
    }

    fn give_back(&self, _window: Option<u64>) -> Result<(), String> {
        self.0.note("give back");
        let shown = self.0.window_shown.borrow();
        let shown = shown.as_ref().is_some_and(|shown| shown());
        self.0.shown_at_give_back.borrow_mut().push(shown);
        if *self.0.give_back_fails.borrow() {
            return Err(String::from("stayed here"));
        }
        Ok(())
    }

    fn goes_back_by_hiding(&self) -> bool {
        *self.0.by_hiding.borrow()
    }
}

/// What the system says of the keys that are down, as a test sets it.
pub struct Held {
    pub held: Cell<ChordHeld>,
    pub changed_in: Cell<ChangedIn>,
    /// Why the menu of a window cannot be kept shut.
    pub menu_fails: RefCell<Option<String>>,
    /// How many times that was asked for.
    pub menus: Cell<usize>,
}

impl Default for Held {
    fn default() -> Self {
        Self {
            held: Cell::new(ChordHeld::NoKey),
            changed_in: Cell::new(ChangedIn::Page),
            menu_fails: RefCell::default(),
            menus: Cell::new(0),
        }
    }
}

#[derive(Default)]
pub struct HeldKeys(pub Rc<Held>);

impl SystemKeys for HeldKeys {
    fn changed_in(&self) -> ChangedIn {
        self.0.changed_in.get()
    }

    fn chord_held(&self) -> ChordHeld {
        self.0.held.get()
    }

    fn keep_menu_shut(&self, _window: Option<u64>) -> Result<(), String> {
        self.0.menus.set(self.0.menus.get() + 1);
        self.0.menu_fails.borrow().clone().map_or(Ok(()), Err)
    }
}

/// Presses the key that types `text` and lets it go.
pub fn tap<W: ComponentHandle>(window: &W, text: &str) {
    let text = SharedString::from(text);
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

/// The same with Control held.
pub fn tap_with_control<W: ComponentHandle>(window: &W, text: &str) {
    tap_with(window, Key::Control, text);
}

/// The same with `held` down.
pub fn tap_with<W: ComponentHandle>(window: &W, held: Key, text: &str) {
    let held = SharedString::from(held);
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: held.clone() });
    tap(window, text);
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: held });
}

/// The same for a key that types nothing.
pub fn tap_key<W: ComponentHandle>(window: &W, key: Key) {
    tap(window, SharedString::from(key).as_str());
}

/// Types `text`, a character at a time.
pub fn type_text<W: ComponentHandle>(window: &W, text: &str) {
    for character in text.chars() {
        tap(window, &character.to_string());
    }
}
