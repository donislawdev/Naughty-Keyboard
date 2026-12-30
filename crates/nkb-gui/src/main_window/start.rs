//! The start page of the main window (`ux-spec.md` 5.1): what the program does,
//! and a box for the first value, before the first value goes anywhere else.
//!
//! # Alone, and then never again
//!
//! The first run opens the window on this page with no small window beside it: two
//! windows at once, with nothing saying which is which, was the first thing people
//! stumbled over (`D109`). The small one comes when this page is left, whichever
//! way - a button, a page at the left edge, the help, the closing of the window -
//! and also when the window could not be opened at all, or the run would show
//! nothing. Leaving is remembered, and the next start goes without the page.
//!
//! 🔴 The small window is shown BEFORE this one is hidden. The toolkit ends its
//! event loop when the last window on the screen goes, and the run with it.
//!
//! # The value belongs in the box
//!
//! While this page has the keyboard, a press of the shortcut is the first try. So
//! the window does not hand the keyboard back to a field as it does from its other
//! pages, it puts it into the box ([`AtASend::Takes`]). What came is then named,
//! because a first value is one nobody chose, and what stands in the box is a line
//! of codes (`UX-GUI-104`).
//!
//! # Remembered by the worker
//!
//! That the page was left is one key of the settings file, and the worker owns the
//! settings for the run. It also starts the pack over (`D109`): what went into the
//! box was a try, and testing begins at the first value.
//!
//! [`AtASend::Takes`]: crate::on_request::AtASend::Takes

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use nkb_adapters::coded::{coded_line, unmarked};
use nkb_adapters::i18n::{self, StartLabel};
use nkb_adapters::page::{Changed, Step};
use nkb_adapters::query::{KeyPress, Pressed};
use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};
use slint::ComponentHandle as _;

use super::pages::{Came, Shown, Side};
use super::{Main, Open, Place, standing};
use crate::callbacks::on;
use crate::focus::{HANDLE_WAIT, POLL};
use crate::live::{Command, InUseNow, in_use_now};
use crate::look::{MainWindow, Page, StartData};
use crate::trial::{Trial, TrialKey};

/// A value of a pack in the box, as it is named.
struct Arrived {
    name: String,
    breaks: String,
}

/// The box, and what came into it.
pub struct Start {
    trial: RefCell<Trial>,
    /// The value typed into the box last, and none once the box was emptied: what
    /// a person types by hand is no value of a pack.
    arrived: RefCell<Option<Arrived>>,
    /// The shortcut that types the next value, where it can be named.
    keys: Cell<Option<HotkeyChord>>,
}

impl Start {
    #[must_use]
    pub fn new(now: &InUseNow) -> Self {
        Self {
            trial: RefCell::default(),
            arrived: RefCell::default(),
            keys: Cell::new(now.keys_of(HotkeyAction::NextValue)),
        }
    }

    /// Puts the keyboard in the box.
    pub(super) fn to_box(&self, window: &MainWindow) {
        window.global::<StartData<'_>>().set_wanted(true);
    }

    /// One key press in the box. The answer says whether the box took it.
    pub fn typed(&self, window: &MainWindow, key: TrialKey<'_>) -> bool {
        let pressed = self.trial.borrow_mut().press(key);
        if pressed == Pressed::Changed {
            // Emptied, by the keys that clear a line before a value or by hand:
            // what comes next is another text, with another name.
            if self.trial.borrow().text().is_empty() {
                self.arrived.take();
            }
            self.draw_box(window);
        }
        pressed != Pressed::NotOurs
    }

    /// Names the value that has just been typed into the box. The worker says it
    /// once the value was sent, which may be before the box has read its last key.
    pub fn name(&self, window: &MainWindow, name: String, breaks: String) {
        self.arrived.replace(Some(Arrived { name, breaks }));
        self.draw_box(window);
    }

    /// Called after every key, so nothing here reads the whole text (R11).
    fn draw_box(&self, window: &MainWindow) {
        let data = window.global::<StartData<'_>>();
        let trial = self.trial.borrow();
        let (before, after) = (coded_line(trial.before()), coded_line(trial.after()));
        data.set_plain((unmarked(&before) + &unmarked(&after)).into());
        data.set_marked(before.into());
        data.set_marked_after(after.into());
        let arrived = self.arrived.borrow();
        // Not over an empty box, which says that nothing has arrived.
        let arrived = arrived.as_ref().filter(|_| !trial.text().is_empty());
        let words = |of: fn(&Arrived) -> &str| arrived.map(of).unwrap_or_default().into();
        data.set_name(words(|arrived| &arrived.name));
        data.set_about(words(|arrived| &arrived.breaks));
        data.set_status(match arrived {
            Some(_) => i18n::start_label(StartLabel::Arrived).into(),
            None if trial.text().is_empty() => i18n::start_label(StartLabel::NothingYet).into(),
            // Typed by hand, and the keys are still to be tried.
            None => data.get_press(),
        });
    }
}

/// A page with no list and nothing to choose: its keys are the box's, and the
/// window's own are the window's.
impl Shown for Start {
    fn draw(&self, window: &MainWindow, _: &Side, changed: Changed) {
        if changed.page {
            let (press, _) = i18n::help_press(self.keys.get());
            window.global::<StartData<'_>>().set_press(press.into());
            self.draw_box(window);
        }
    }

    fn look_there(&self, _: &MainWindow) {}

    fn in_list(&self, _: &MainWindow) -> bool {
        false
    }

    fn to_list(&self) -> Changed {
        Changed::NOTHING
    }

    fn start(&self, window: &MainWindow) {
        self.to_box(window);
    }

    fn has_lines(&self) -> bool {
        true
    }

    fn press(&self, _: KeyPress<'_>) -> (bool, Changed) {
        (false, Changed::NOTHING)
    }

    fn wipe(&self) -> bool {
        false
    }

    fn step(&self, _: &MainWindow, _: Step) -> Changed {
        Changed::NOTHING
    }

    fn enter(&self, _: &MainWindow) -> Came {
        Came::Stayed(Changed::NOTHING)
    }

    fn pick(&self, _: &MainWindow, _: usize) -> Changed {
        Changed::NOTHING
    }

    fn told(&self, now: &InUseNow) -> Changed {
        let keys = now.keys_of(HotkeyAction::NextValue);
        if self.keys.replace(keys) == keys {
            return Changed::NOTHING;
        }
        Changed {
            page: true,
            ..Changed::NOTHING
        }
    }
}

impl Main {
    /// The first run: opens the window on its start page, alone, and `appear` shows
    /// the small one when that page is left.
    ///
    /// It opens once the worker has said which pack is in use, so that the page
    /// names the shortcut and the list behind it is whole - or without that, when
    /// the worker takes too long. Called before the event loop runs, which hears
    /// the wait once it does (`slint.md` 1.9).
    pub fn welcome(self: &Rc<Self>, appear: Box<dyn FnOnce()>) {
        self.appear.replace(Some(appear));
        self.welcome_once_ready(Instant::now());
    }

    fn welcome_once_ready(self: &Rc<Self>, since: Instant) {
        let ready = in_use_now(&self.wiring.in_use).pack.is_some();
        if ready || since.elapsed() >= HANDLE_WAIT {
            self.open_at(Place::Page(Page::Start));
            return;
        }
        slint::Timer::single_shot(POLL, on(self, move |main| main.welcome_once_ready(since)));
    }

    /// Shows the small window, the first time only. The answer says whether this
    /// was it.
    pub(super) fn show_small(&self) -> bool {
        let appear = self.appear.take();
        appear.map(|appear| appear()).is_some()
    }

    /// The start page is behind the person, and is remembered as that. The answer
    /// says whether it was not before.
    pub(super) fn begin(&self) -> bool {
        let first = self.show_small();
        if first {
            // A worker that is gone is a program that is closing, and the next
            // start asks again.
            let _ = self.wiring.commands.send(Command::WelcomeDone);
        }
        first
    }
}

impl Open {
    pub(super) fn start_page(&self) -> &Start {
        self.start
            .get_or_init(|| Start::new(&in_use_now(&self.main.wiring.in_use)))
    }

    /// The window goes on with another page. The small window is there from now on,
    /// and this one makes room for it.
    pub(super) fn leave_start(&self) {
        // Asked first: the small window may have the keyboard for a moment as it
        // comes.
        let here = self.has_keyboard();
        if !self.main.begin() {
            return;
        }
        // Whatever was in front when the program was started is no field that
        // somebody chose to test.
        if here {
            self.lose_the_field();
        }
        standing::make_room(&self.window);
    }

    /// Whether a value typed now is meant for the box.
    pub(super) fn is_starting(&self) -> bool {
        self.window.get_page() == Page::Start
    }

    /// A value has been typed somewhere - into the box, when the keyboard is here.
    pub(super) fn arrived(&self, name: String, breaks: String) {
        if self.is_starting() && self.has_keyboard() {
            self.start_page().name(&self.window, name, breaks);
        }
    }
}
