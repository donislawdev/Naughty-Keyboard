//! What a key and a click come to in the main window, whichever page is
//! shown.

use nkb_adapters::i18n;
use nkb_adapters::page::Changed;
use nkb_adapters::query::KeyPress;
use nkb_app::Ended;

use super::keys::{Asks, asked};
use super::pages::Came;
use super::{Elsewhere, Open};
use crate::live::Command;
use crate::look::{Page, SaidKind};

impl Open {
    /// One key press anywhere in the window. The answer says whether it was
    /// used.
    pub(super) fn press(&self, press: KeyPress<'_>) -> bool {
        match asked(press) {
            Asks::Escape => self.escape(),
            Asks::Enter => self.enter(),
            Asks::Search => self.to_search(),
            Asks::Turn(page) => self.show_page(page),
            Asks::Help => self.ask_for_help(),
            Asks::Collapse => self.collapse(),
            Asks::Step(step) => {
                let changed = self.shown().step(&self.window, step);
                self.moved(changed);
            }
            Asks::Other => {
                if !self.window.get_keys_free() && self.shown().has_lines() {
                    return false;
                }
                let (used, changed) = self.shown().press(press);
                if changed.anything() {
                    self.moved(changed);
                }
                return used;
            }
        }
        true
    }

    /// Escape goes back one step at a time: out of a new shortcut, out of the
    /// search and out of the help first, then out of the window.
    fn escape(&self) {
        if self.stop_waiting() {
            return;
        }
        if self.shown().wipe() {
            self.moved(Changed::ALL);
        } else if !self.back_from_help() {
            self.close();
        }
    }

    /// What is shown is what the shortcut types next, and the keyboard is back
    /// in the field for it.
    fn enter(&self) {
        let came = self.shown().enter(&self.window);
        match came {
            Came::Stayed(changed) => self.moved(changed),
            Came::Use(command) => {
                // The window goes, so the small one says what stopped it.
                if let Err(line) = self.ask(command) {
                    (self.main.wiring.say)(line);
                }
                self.close();
            }
        }
    }

    /// A click on a button of the page, which Enter may be the key of. The
    /// window stays: a person with a hand on the mouse is reading, and the page
    /// says what to press now. Nothing happens where the page has nothing to
    /// use, and it says that too.
    pub(super) fn ask_here(&self, command: Option<Command>) {
        if let Some(command) = command
            && let Err(line) = self.ask(command)
        {
            self.say(&line, SaidKind::Bad);
        }
    }

    /// Asks the worker. It is gone only when the shortcuts died, which the
    /// small window said then - said again, so that a click is not lost without
    /// a word.
    fn ask(&self, command: Command) -> Result<(), String> {
        self.main
            .wiring
            .commands
            .send(command)
            .map_err(|_| i18n::ended(Ended::ShortcutsGone).unwrap_or_default())
    }

    fn to_search(&self) {
        // There is nothing to search on the start page, and somebody who looks for
        // a value has seen enough of it.
        if self.is_starting() {
            self.show_page(Page::Values);
        }
        self.window.set_at_list(true);
        self.window.invoke_focus_keys();
        self.draw(self.shown().to_list());
    }

    pub(super) fn pick(&self, row: i32) {
        if let Ok(row) = usize::try_from(row) {
            let changed = self.shown().pick(&self.window, row);
            self.draw(changed);
        }
    }

    pub(super) fn wipe(&self) {
        if self.shown().wipe() {
            self.draw(Changed::ALL);
            self.shown().look_there(&self.window);
        }
    }

    pub(super) fn go(&self, to: Elsewhere) {
        if let Some(line) = (self.main.wiring.go)(to) {
            self.say(&line, SaidKind::Bad);
        }
    }

    /// The small window is all the person wants to see now.
    pub(super) fn to_small(&self) {
        self.close();
        self.go(Elsewhere::SmallWindow);
    }
}
