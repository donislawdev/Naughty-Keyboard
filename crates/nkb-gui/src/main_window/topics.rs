//! A page that is a list of topics - the settings, the help: what is beside the
//! list is one topic, to read or to choose something in.
//!
//! What the keys do is the same on both, and it stands here once: the arrows walk
//! the list, Enter and the right arrow go to the topic, and the left arrow comes
//! back from it, where nothing in the topic has a use for it.

use std::cell::RefMut;

use nkb_adapters::page::{self, Changed, Step};
use nkb_adapters::query::KeyPress;
use nkb_adapters::thing_list::ThingList;

use super::pages::{Came, Listed, Shown, Side, head, look_at, mark};
use crate::live::InUseNow;
use crate::look::MainWindow;

/// What such a page has of its own.
pub(super) trait Topics {
    fn list(&self) -> RefMut<'_, ThingList>;

    fn head(&self) -> page::Head;

    /// Draws the topic that is shown now.
    fn draw_topic(&self, window: &MainWindow);

    /// Whether the topic is still to take the keyboard it was given.
    fn wanted(&self, window: &MainWindow) -> bool;

    /// Gives the topic the keyboard: its first control, or the text itself where
    /// there is only something to read.
    fn to_topic(&self, window: &MainWindow);

    fn seen_again(&self, _: &MainWindow) {}

    fn told(&self, _: &InUseNow) -> Changed {
        Changed::NOTHING
    }
}

impl<T: Topics> Shown for T {
    fn draw(&self, window: &MainWindow, side: &Side, changed: Changed) {
        if changed.list {
            let list = self.list();
            side.draw(
                window,
                Listed {
                    lines: &list.lines(None),
                    query: list.query(),
                    found: list.found(),
                    nothing: "",
                },
            );
        }
        if changed.page {
            window.set_head(head(self.head()));
            self.draw_topic(window);
        }
        if changed.anything() {
            let list = self.list();
            mark(window, list.chosen_row(), list.cursor_row());
        }
    }

    fn look_there(&self, window: &MainWindow) {
        look_at(window, self.list().at(), None);
    }

    fn in_list(&self, window: &MainWindow) -> bool {
        window.get_keys_free() && !self.wanted(window)
    }

    /// The window took the keyboard, and with it the arrows.
    fn to_list(&self) -> Changed {
        Changed::NOTHING
    }

    /// A person looks for a topic first - where they can see the list.
    fn start(&self, window: &MainWindow) {
        if window.get_one_column() {
            self.to_topic(window);
        }
    }

    fn seen_again(&self, window: &MainWindow) {
        Topics::seen_again(self, window);
    }

    /// None to type in, but what is in the topic has the keys, and a letter
    /// pressed there would change a list the person is not looking at.
    fn has_lines(&self) -> bool {
        true
    }

    fn press(&self, press: KeyPress<'_>) -> (bool, Changed) {
        self.list().press(press)
    }

    fn wipe(&self) -> bool {
        self.list().wipe()
    }

    fn step(&self, window: &MainWindow, step: Step) -> Changed {
        if !self.in_list(window) {
            if step == Step::Out {
                window.invoke_focus_keys();
            }
            return Changed::NOTHING;
        }
        if step == Step::In && self.list().at().is_some() {
            self.to_topic(window);
            return Changed::NOTHING;
        }
        self.list().step(step)
    }

    /// Enter in the list goes to the topic. A control took it already.
    fn enter(&self, window: &MainWindow) -> Came {
        if !self.in_list(window) {
            return Came::Stayed(Changed::NOTHING);
        }
        let entered = self.list().enter();
        Came::Stayed(entered.unwrap_or_else(|| {
            self.to_topic(window);
            Changed::NOTHING
        }))
    }

    fn pick(&self, window: &MainWindow, row: usize) -> Changed {
        let changed = self.list().pick(row);
        self.start(window);
        changed
    }

    fn told(&self, now: &InUseNow) -> Changed {
        Topics::told(self, now)
    }
}
