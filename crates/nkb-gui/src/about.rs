//! The About window on the main thread: opened by a click on the palette's
//! link, closed by Esc, its Close button, the window's close button or by
//! leaving it (the owner's point 4 of 2026-10-10).
//!
//! # The shortcuts window's ways, without the pause
//!
//! Nothing here records a key, so the palette keeps its shortcuts while the
//! window is open. The keyboard is taken as it opens, so Esc closes it, and
//! handed back when it closes, to the window the tester was in - the pack
//! window's reason: the next press of a shortcut belongs in the field under
//! test. Leaving for another window closes it without handing the keyboard
//! back, because it is where the tester put it (`OBS-147`) - and minimizing
//! it is leaving, made safe the pack window's way (`on_request`, `OBS-183`).
//!
//! # Where the facts come from
//!
//! The package manifest - the version, the author, the licence, the two
//! addresses, read by `nkb_adapters::about`, which the browser extension's
//! window reads too - and the build, which says the year the copyright names
//! (`crates/nkb-cli/file_details.rs`). The same build puts the same words into
//! the file's details, and `tests/file_details.rs` holds [`facts`] and
//! [`copyright`] to what the built `nkb-gui.exe` carries.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

pub use nkb_adapters::about::{facts, shown_address};
use nkb_adapters::i18n::{self, AboutLabel, Environment, Startup};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::focus::{HANDLE_WAIT, POLL, window_handle};
use crate::on_request::{self, Later, Ready, Requested};
use crate::packs::{Keyboard, SystemKeyboard, build_before_the_loop, forget_held_modifiers};
use crate::shortcut_list::{Key, key_of};
use crate::{AboutWindow, Fact};

/// The copyright line: the year the build names and the author.
#[must_use]
pub fn copyright() -> String {
    i18n::about_copyright(env!("NKB_FIRST_YEAR"), &nkb_adapters::about::author())
}

/// The About window, labelled once.
pub struct About {
    window: AboutWindow,
    open: Cell<bool>,
    keyboard: Box<dyn Keyboard>,
    /// Puts a line in the palette's message band.
    say: Box<dyn Fn(String)>,
}

impl About {
    /// The window, labelled and wired, not yet shown.
    #[must_use]
    pub fn new(
        window: AboutWindow,
        keyboard: Box<dyn Keyboard>,
        say: Box<dyn Fn(String)>,
    ) -> Rc<Self> {
        label(&window);
        // After the words, which are part of what the layout measures - the
        // pack window's reason (`OBS-154`).
        build_before_the_loop(window.window());
        let about = Rc::new(Self {
            window,
            open: Cell::new(false),
            keyboard,
            say,
        });
        let weak = Rc::downgrade(&about);
        about
            .window
            .on_pressed(move |text, _control, _alt, _shift, _meta| {
                weak.upgrade()
                    .is_some_and(|about| about.press(text.as_str()))
            });
        let weak = Rc::downgrade(&about);
        about.window.on_close_clicked(move || {
            if let Some(about) = weak.upgrade() {
                about.close();
            }
        });
        let weak = Rc::downgrade(&about);
        about.window.on_deactivated(move || {
            if let Some(about) = weak.upgrade() {
                about.left();
            }
        });
        let weak = Rc::downgrade(&about);
        about.window.on_activated(move || {
            if let Some(about) = weak.upgrade() {
                forget_held_modifiers(about.window.window());
            }
        });
        let weak = Rc::downgrade(&about);
        about.window.window().on_close_requested(move || {
            if let Some(about) = weak.upgrade() {
                about.close();
            }
            // Hidden already, after the keyboard went back - see `close`.
            slint::CloseRequestResponse::KeepWindowShown
        });
        about
    }

    /// The window as the palette has it: made at its first opening, with the
    /// system's keyboard, and kept from then on ([`Later`] says why).
    #[must_use]
    pub fn later(say: Box<dyn Fn(String)>) -> Rc<Later<Self>> {
        Later::new(say, |say| {
            Ok(Self::new(
                AboutWindow::new()?,
                Box::new(SystemKeyboard::default()),
                say,
            ))
        })
    }

    /// Whether the window is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// The window, for a test that reads what it shows.
    #[must_use]
    pub fn window(&self) -> &AboutWindow {
        &self.window
    }

    /// Opens the window with the keyboard in it. Asked again while open, it
    /// brings the window back should it stand minimized, and asks for the
    /// keyboard again. A window that does not open says so in the palette.
    pub fn open(self: &Rc<Self>) {
        if !self.is_open() {
            // Before the window shows: afterwards the answer is the window.
            self.keyboard.remember();
        }
        if let Err(error) = on_request::bring_up(self.window.window()) {
            self.open.set(false);
            (self.say)(i18n::startup_failure(
                Startup::WindowFailed,
                &error.to_string(),
            ));
            return;
        }
        self.open.set(true);
        self.window.invoke_focus_keys();
        self.take_keyboard(Instant::now());
    }

    /// Hands the keyboard back and hides the window, in that order, for the
    /// reason `Packs::close` gives: once hidden, the system has already given
    /// the foreground away. A window already closed is hidden all the same,
    /// with nothing handed back - `Packs::close` says why.
    pub fn close(&self) {
        if self.open.replace(false)
            && let Err(reason) = self.keyboard.give_back(window_handle(self.window.window()))
        {
            (self.say)(i18n::environment(Environment::FocusNotReturned, &reason));
        }
        let _ = self.window.hide();
    }

    /// The window stopped being the active one: the tester is elsewhere, and
    /// the keyboard stays where they put it. Hidden once the event is over,
    /// for the reason `on_request` gives.
    fn left(self: &Rc<Self>) {
        if !on_request::has_left(self.window.window()) {
            return;
        }
        self.open.set(false);
        on_request::hide_once_left(
            self,
            |about| !about.is_open(),
            |about| about.window.window(),
        );
    }

    /// Asks for the keyboard as soon as the window has a handle to ask with -
    /// the pack window's poll, for the same measured reason.
    fn take_keyboard(self: &Rc<Self>, started: Instant) {
        let handle = window_handle(self.window.window());
        if handle.is_none() && started.elapsed() < HANDLE_WAIT {
            let weak = Rc::downgrade(self);
            slint::Timer::single_shot(POLL, move || {
                if let Some(about) = weak.upgrade()
                    && about.is_open()
                {
                    about.take_keyboard(started);
                }
            });
            return;
        }
        self.take_with(handle);
    }

    /// What the poll ends in. Public so a test with no handle to wait for
    /// reaches the same code.
    pub fn take_with(&self, handle: Option<u64>) {
        if let Err(reason) = self.keyboard.take(handle) {
            (self.say)(i18n::environment(Environment::AboutFocusNotTaken, &reason));
        }
    }

    /// Esc closes, and every other key travels on.
    fn press(&self, text: &str) -> bool {
        if key_of(text) != Key::Escape {
            return false;
        }
        self.close();
        true
    }
}

/// Every word and every fact - none of them changes while the program runs.
fn label(window: &AboutWindow) {
    window.set_window_title(i18n::about_label(AboutLabel::Title).into());
    window.set_heading(i18n::about_label(AboutLabel::Heading).into());
    window.set_summary(i18n::about_label(AboutLabel::Summary).into());
    let facts: Vec<Fact> = facts()
        .into_iter()
        .map(|(label, value)| Fact {
            label: label.into(),
            value: value.into(),
        })
        .collect();
    window.set_facts(ModelRc::new(VecModel::from(facts)));
    window.set_copyright(copyright().into());
    window.set_warranty(i18n::about_label(AboutLabel::Warranty).into());
    window.set_licence_text(i18n::about_label(AboutLabel::LicenceText).into());
    window.set_close_label(i18n::about_label(AboutLabel::Close).into());
    window.set_close_action(i18n::about_label(AboutLabel::CloseAction).into());
}

impl on_request::InTheWay for About {
    /// Open means holding the keyboard: the window closes when the tester
    /// leaves it (`OBS-147`).
    fn at_a_send(&self) -> on_request::AtASend {
        if self.is_open() {
            on_request::AtASend::Holds
        } else {
            on_request::AtASend::Closed
        }
    }
    fn close(&self) {
        Self::close(self);
    }
}

impl Requested for About {
    fn open(self: &Rc<Self>) {
        Self::open(self);
    }
    fn close(&self) {
        Self::close(self);
    }
    fn when_ready(self: &Rc<Self>, then: Ready) {
        on_request::when_backed(self, |about| about.window.window(), then);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The facts are `nkb_adapters::about`'s, tested there. The year is this
    /// program's, from its build.
    #[test]
    fn the_copyright_names_the_year_of_the_build_and_the_author() {
        assert_eq!(copyright(), "Copyright \u{a9} 2026 DonislawDev");
    }
}
