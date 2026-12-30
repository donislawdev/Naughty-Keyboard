//! The keyboard in the window and out of it again: taken at an opening, given
//! back to the field it came from at the closing or before a value is typed.
//! The header of `main_window` says why the window stays when a person goes
//! elsewhere, and when the field is not known.

use std::rc::Rc;

use nkb_adapters::i18n::{self, Environment};
use nkb_adapters::query::KeyPress;
use slint::ComponentHandle as _;

use super::early::Early;
use super::{Main, Open, Place};
use crate::beside::again;
use crate::focus::{window_handle, with_handle};
use crate::keyboard::forget_held_modifiers;
use crate::look::SaidKind;
use crate::on_request::{self, AtASend, InTheWay};

impl Open {
    /// Asked for again while it stands open: to the front, from the taskbar
    /// too, at `place`. Who holds the keyboard now is the field under test -
    /// unless it is this window, and then nothing is new.
    pub(super) fn come_back(self: &Rc<Self>, place: Place) {
        if self.coming.get() {
            return;
        }
        if !self.has_keyboard() {
            let keyboard = &self.main.wiring.keyboard;
            keyboard.remember();
            self.field_known.set(keyboard.remembers_a_field());
        }
        self.window.window().set_minimized(false);
        // One on the screen already is left as it is, and one that a person
        // hid some other way comes back.
        let _ = self.window.show();
        self.show_place(place);
        self.take_keyboard();
    }

    /// Asks for the keyboard, once the system has a window to give it to.
    pub(super) fn take_keyboard(self: &Rc<Self>) {
        self.coming.set(true);
        on_request::take_the_front(self.window.window());
        self.window.invoke_focus_keys();
        self.shown().start(&self.window);
        with_handle(
            self,
            |open| open.window.window(),
            Self::is_open,
            Self::take_with,
        );
    }

    /// Takes the keyboard for `handle`, and says so when the system keeps it
    /// elsewhere - the letters of a search would go to the application under
    /// test, so silence here would be the worst answer. Public so a test with
    /// no window handle to wait for reaches the same code.
    pub fn take_with(&self, handle: Option<u64>) {
        if !self.coming.take() {
            return;
        }
        again(self.window.window(), self.placed.take());
        let main = &self.main;
        match main.wiring.keyboard.take(handle) {
            Ok(()) => {
                self.holds.set(true);
                self.catch_up();
            }
            Err(reason) => {
                if let Some(early) = self.early.take() {
                    main.back_from(early.handle());
                }
                self.holds.set(false);
                // Nothing will say when a person leaves the field now, so by the
                // time they come here themselves it may be another one.
                self.lose_the_field();
                let line = i18n::environment(Environment::MainFocusNotTaken, &reason);
                self.say(&line, SaidKind::Warn);
            }
        }
    }

    /// The keys that came before the window did, as if they came now - once, and
    /// before any key that comes to the window itself.
    fn catch_up(&self) {
        let typed = self.early.take().map(|early| early.typed());
        for text in typed.unwrap_or_default() {
            if !self.is_open() {
                return;
            }
            self.press(KeyPress {
                text: &text,
                control: false,
                alt: false,
                meta: false,
            });
        }
    }

    /// Closes the window: the keyboard back to the field it came from, when it
    /// is still here and the field is known, and then the window away.
    ///
    /// In THAT order: while the window is in front the program may move the
    /// foreground, and once it is hidden the system has given it to somebody -
    /// measured, see `keyboard`. Not on macOS: a program there stays in front
    /// without a window that takes the keyboard, and what is typed goes nowhere.
    /// So there it goes to the application the window came over, whichever field
    /// the person means by now.
    pub fn close(&self) {
        if self.closed.replace(true) {
            return;
        }
        let main = &self.main;
        main.left.set(main.left.get().by(self.window.window()));
        if (self.field_known.get() || cfg!(target_os = "macos"))
            && self.has_keyboard()
            && let Err(reason) = self.give_back()
        {
            (main.wiring.say)(i18n::environment(Environment::FocusNotReturned, &reason));
        }
        // Now and not with the window: another opening may be here before that.
        self.early.take();
        self.take_back();
        main.folders.stop_choosing();
        // A start page that is closed is left. In THIS order (`start`).
        main.begin();
        let _ = self.window.hide();
        if let Some(tools) = self.tools.get() {
            main.kept.replace(tools.keep());
        }
        main.let_go();
    }

    /// Whether the keyboard is here now: as the system says it, and as the
    /// toolkit last did where the system does not.
    pub(super) fn has_keyboard(&self) -> bool {
        nkb_adapters::is_in_front(self.handle_with_keys()).unwrap_or_else(|| self.holds.get())
    }

    /// The window of ours that has the keyboard for this one: itself, once it is
    /// there. Showing it brings the keyboard a moment before the toolkit says
    /// so, and the system is asked for that moment.
    fn handle_with_keys(&self) -> Option<u64> {
        let own = window_handle(self.window.window());
        let small = self.early.borrow().as_ref().and_then(Early::handle);
        small
            .filter(|_| nkb_adapters::is_in_front(own) != Some(true))
            .or(own)
    }

    /// Hands the keyboard back to the field it was taken from. After this the
    /// field is not known: it is known by having been the one before.
    pub(super) fn give_back(&self) -> Result<(), String> {
        let given = self.main.wiring.keyboard.give_back(self.handle_with_keys());
        if given.is_ok() {
            self.early.take();
            self.holds.set(false);
            self.field_known.set(false);
        }
        given
    }

    /// The toolkit says that the keyboard came. On Windows showing the window
    /// brings it, a moment before [`Self::take_with`] asks for it. Public, like
    /// [`Self::left`], for a test, which has no system to say it.
    pub fn entered(&self) {
        self.holds.set(true);
        forget_held_modifiers(self.window.window());
        self.shown().seen_again(&self.window);
        self.look_into_folders();
        self.catch_up();
    }

    /// Whether the window is still being made: it was asked for, and the system
    /// has not been asked for the keyboard yet.
    pub(super) fn is_coming(&self) -> bool {
        self.coming.get()
    }

    /// Makes way for a value, and answers whether the keyboard is out of the
    /// window. Where it leaves only a window that is hidden, the window closes:
    /// staying on the screen, it would have the value typed into itself.
    ///
    /// A window still being made is given up: it would take the keyboard back in
    /// the middle of the value.
    pub(super) fn step_back(&self) -> bool {
        let mut goes = self.is_coming();
        if self.has_keyboard() {
            if !self.field_known.get() {
                return false;
            }
            if self.main.wiring.keyboard.goes_back_by_hiding() {
                goes = true;
            } else if self.give_back().is_err() || self.has_keyboard() {
                return false;
            }
        }
        if goes {
            self.close();
        }
        true
    }

    /// The toolkit says that the keyboard went. The window stays (the module
    /// header).
    pub fn left(&self) {
        self.stop_waiting();
        if self.is_open() && on_request::has_left(self.window.window()) {
            self.holds.set(false);
            self.lose_the_field();
        }
    }

    /// A person may have been somewhere else since the window opened, so which
    /// field they mean is not known - unless only hiding gives the keyboard back.
    /// The desktop then gives it to the window used last, and that is the field.
    ///
    /// Said there of a person who went nowhere, too: letting go of the shortcut
    /// that opened the window reaches it as the keyboard gone and back, some
    /// 0.1 s after the opening (measured 2026-12-29 on GNOME, three runs of three).
    pub(super) fn lose_the_field(&self) {
        if !self.main.wiring.keyboard.goes_back_by_hiding() {
            self.field_known.set(false);
        }
    }
}

impl InTheWay for Main {
    fn at_a_send(&self) -> AtASend {
        match self.window() {
            None => AtASend::Closed,
            Some(_) if self.folders.is_choosing() => AtASend::Choosing,
            Some(open) if open.is_starting() && open.has_keyboard() => AtASend::Takes,
            Some(open) if open.is_starting() => AtASend::Away,
            Some(open) if open.is_coming() || open.has_keyboard() => AtASend::Holds,
            Some(_) => AtASend::Away,
        }
    }

    /// The keyboard goes back and the window stays (the module header) - or it
    /// goes into the box of the start page, which is where the value goes.
    fn stand_aside(&self) -> bool {
        let Some(open) = self.window() else {
            return true;
        };
        if open.is_starting() {
            open.start_page().to_box(&open.window);
            return true;
        }
        open.step_back()
    }
}
