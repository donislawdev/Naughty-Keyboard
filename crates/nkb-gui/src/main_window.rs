//! The main window: one window for everything that is not the small one
//! (`D228`), on the main thread.
//!
//! What a page shows, which line is chosen and what a key comes to is decided
//! in `nkb-adapters` (`values_page`, `generators_page`), with no window. This
//! module opens and closes the window, hands the keys to the page that is shown
//! (`pages`) and asks the worker for what a click means. Nothing in it needs
//! a screen to be tested: the keyboard is a trait, the worker a channel, the
//! rest of the program a closure.
//!
//! # Made when it opens, gone when it closes
//!
//! The window is made at every opening and dropped once it is closed, so that a
//! program that stands on the screen all day costs what its small window costs.
//! What a person set up in it - its place and its size - is kept by [`Main`],
//! which lives as long as the program.
//!
//! # The keyboard
//!
//! The small window refuses the keyboard (`D62`), so this one takes it when it
//! opens and hands it back to the field it was taken from when it closes, in
//! that order, for the reasons `keyboard` gives.
//!
//! # Left open
//!
//! A person who goes to another window finds this one where it was (`D231`). A
//! press of the shortcut that types a value is still meant for the field under
//! test and never for this window, so when the press finds the keyboard here,
//! the keyboard goes back to the field first and the window stays. That is
//! possible once: after a person has been elsewhere the program does not know
//! which field they mean, and a value typed into a guess would be worse than
//! none. The press then types nothing and says to click the field.

mod early;
pub mod generators;
mod holding;
mod keys;
pub mod pages;
mod reading;
mod standing;
pub mod values;
mod wire;

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::mpsc::Sender;
use std::time::Duration;

use nkb_adapters::SystemClock;
use nkb_adapters::generators_page::GeneratorsPage;
use nkb_adapters::i18n::{self, Startup};
use nkb_adapters::page::Changed;
use nkb_adapters::query::KeyPress;
use nkb_adapters::values_page::{Library, ValuesPage};
use nkb_app::{Clock as _, Ended};
use nkb_core::screens::Point;
use slint::ComponentHandle;

use crate::callbacks::on;
use crate::dress::{Look, dress};
use crate::focus::POLL;
use crate::keyboard::Keyboard;
use crate::live::{Command, InUse, MainNews, in_use_now};
use crate::look::{MainWindow, Page, SaidKind};
use crate::main_words;
use crate::on_request::{AtASend, InTheWay};
use crate::pack_folders::SharedFolders;
use early::Early;
use generators::Generators;
use keys::{Asks, asked};
use pages::{Came, Shown, Side};
pub use reading::LIST_WAIT;
use reading::Reader;
use standing::Left;
use values::Values;

/// How long after the window has gone its memory is given back: the toolkit
/// lets go of the last of it a few turns of the event loop later.
const SETTLED: Duration = Duration::from_millis(200);

/// How often at the least an open window looks whether its packs have been
/// read.
const SELDOM: Duration = Duration::from_millis(250);

/// What a person asks for in this window that is somewhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elsewhere {
    /// The small window, which is on the screen all the time unless it was
    /// minimized.
    SmallWindow,
    GitHub,
    Donate,
    /// The folders a person's own packs are in.
    Folders,
    Tools,
    Settings,
    Help,
}

/// What this window needs from the rest of the program.
pub struct Wiring {
    pub keyboard: Box<dyn Keyboard>,
    pub commands: Sender<Command>,
    pub in_use: InUse,
    pub folders: SharedFolders,
    /// Puts a line in the small window, where every sentence goes that this
    /// window is not there to show.
    pub say: Box<dyn Fn(String)>,
    /// Goes elsewhere, and answers with what to say when it did not get there.
    pub go: Box<dyn Fn(Elsewhere) -> Option<String>>,
}

thread_local! {
    /// The main window of THIS thread - the main one - for the answers of the
    /// worker to find. They come from its thread, where an `Rc` cannot go.
    static MAIN: RefCell<Weak<Main>> = const { RefCell::new(Weak::new()) };
}

/// Hands one answer of the worker to the window, on the main thread.
pub(crate) fn hear(news: MainNews) {
    if let Some(main) = MAIN.with(|slot| slot.borrow().upgrade()) {
        main.heard(news);
    }
}

/// The packs of an open window are read again: the folders they come from have
/// changed.
pub(crate) fn folders_changed() {
    if let Some(main) = MAIN.with(|slot| slot.borrow().upgrade()) {
        main.read_anew(false);
    }
}

/// What stays of the main window between its openings, and the window while it
/// is open.
pub struct Main {
    wiring: Wiring,
    look: Cell<Look>,
    left: Cell<Left>,
    reader: Reader,
    open: RefCell<Option<Rc<Open>>>,
}

impl Main {
    /// Nothing on the screen yet - and registered as the one the worker's
    /// answers find.
    #[must_use]
    pub fn new(wiring: Wiring, look: Look) -> Rc<Self> {
        let main = Rc::new(Self {
            wiring,
            look: Cell::new(look),
            left: Cell::default(),
            reader: Reader::default(),
            open: RefCell::new(None),
        });
        MAIN.with(|slot| *slot.borrow_mut() = Rc::downgrade(&main));
        main
    }

    /// The window, while it is open.
    #[must_use]
    pub fn window(&self) -> Option<Rc<Open>> {
        self.open
            .borrow()
            .as_ref()
            .filter(|open| open.is_open())
            .map(Rc::clone)
    }

    /// Opens the window on the pack in use with the keyboard in it - or, open
    /// already, brings it to the front as it is, search and all.
    pub fn open(self: &Rc<Self>) {
        if let Some(open) = self.window() {
            open.come_back();
            return;
        }
        // Before the window is there: afterwards the answer is the window.
        let keyboard = &self.wiring.keyboard;
        keyboard.remember();
        let early = Early::take(keyboard.as_ref());
        let meanwhile = early.as_ref().and_then(Early::handle);
        // Read while the window is being made.
        self.reader.begin(&self.wiring.folders.borrow());
        match Open::on_screen(self, early) {
            Ok(open) => {
                *self.open.borrow_mut() = Some(Rc::clone(&open));
                open.take_keyboard();
            }
            Err(error) => {
                if meanwhile.is_some() {
                    let _ = self.wiring.keyboard.give_back(meanwhile);
                }
                (self.wiring.say)(i18n::startup_failure(
                    Startup::WindowFailed,
                    &error.to_string(),
                ));
            }
        }
    }

    /// Closes the window, when it is open.
    pub fn close(&self) {
        if let Some(open) = self.window() {
            open.close();
        }
    }

    /// Says every word of the window again: the windows speak another language
    /// now (`D224`). The packs are read again for it, because their names and
    /// what they break are words too.
    pub fn reword(&self) {
        if let Some(open) = self.window() {
            open.reword();
            self.read_anew(true);
        }
    }

    /// Reads the packs of an open window again. `reworded`, when what was read
    /// says the same things in other words.
    fn read_anew(&self, reworded: bool) {
        if let Some(open) = self.window() {
            self.reader.begin_anew(&self.wiring.folders.borrow());
            open.wait_for_packs(reworded);
        }
    }

    /// One answer of the worker, on the main thread.
    pub fn heard(&self, news: MainNews) {
        let Some(open) = self.window() else {
            return;
        };
        match news {
            MainNews::InUse => open.told(),
            MainNews::NotChosen(lines) => open.say(&lines.join(" "), SaidKind::Bad),
            MainNews::Copied { said, done } => {
                open.say(&said, if done { SaidKind::Good } else { SaidKind::Bad });
            }
        }
    }

    /// Makes every opening wait `wait` for its list instead of [`LIST_WAIT`] -
    /// for a test: zero shows the window while it reads, and a long wait opens
    /// it with its list however slow the build that runs the test.
    pub fn set_list_wait(&self, wait: Duration) {
        self.reader.set_wait(wait);
    }

    /// Drops the window once the event that closed it is over: it may be one of
    /// the window's own, which must not lose the window under it.
    fn let_go(self: &Rc<Self>) {
        slint::Timer::single_shot(
            Duration::ZERO,
            on(self, |main| {
                let closed = main.open.borrow_mut().take_if(|open| !open.is_open());
                if closed.is_some() {
                    drop(closed);
                    slint::Timer::single_shot(SETTLED, nkb_adapters::give_back_unused);
                }
            }),
        );
    }
}

/// The window from one opening to its closing.
pub struct Open {
    window: MainWindow,
    /// Both ways while the window is open. `Main::let_go` cuts it.
    main: Rc<Main>,
    side: Side,
    values: Values,
    /// Made when somebody turns to it.
    generators: OnceCell<Generators>,
    /// The packs are being read, and whether what comes says the same things
    /// in other words.
    reading: Cell<Option<bool>>,
    /// Where the window was put, for `standing::again`.
    placed: Cell<Option<Point>>,
    closed: Cell<bool>,
    /// The keyboard is here, as far as the toolkit has said.
    holds: Cell<bool>,
    /// The small window has the keyboard until this one is there.
    early: RefCell<Option<Early>>,
    /// The keyboard can go back to the field it came from: it came from another
    /// program, and nobody has been anywhere else since.
    field_known: Cell<bool>,
}

impl Open {
    /// The window made, filled, put in its place and shown.
    fn on_screen(main: &Rc<Main>, early: Option<Early>) -> Result<Rc<Self>, slint::PlatformError> {
        let window = MainWindow::new()?;
        dress(&window, main.look.get());
        main_words::say_in(&window);
        let now = values::now_of(&in_use_now(&main.wiring.in_use));
        let read = main.reader.first();
        let late = read.is_none();
        let library = read.unwrap_or_else(|| Library::being_read(SystemClock.today()));
        let side = Side::on(&window);
        let values = Values::on(&window, ValuesPage::new(library, now));
        values.draw(&window, &side, Changed::ALL);
        values.look_there(&window);
        let open = Rc::new(Self {
            window,
            main: Rc::clone(main),
            side,
            values,
            generators: OnceCell::new(),
            reading: Cell::new(None),
            placed: Cell::new(None),
            closed: Cell::new(false),
            holds: Cell::new(early.is_some()),
            early: RefCell::new(early),
            field_known: Cell::new(main.wiring.keyboard.remembers_a_field()),
        });
        wire::wire(&open);
        if late {
            open.wait_for_packs(false);
        }
        open.placed
            .set(standing::stand(&open.window, main.left.get()));
        open.window.show()?;
        Ok(open)
    }

    /// Whether the window has not been closed.
    #[must_use]
    pub fn is_open(&self) -> bool {
        !self.closed.get()
    }

    /// The window, for a test that reads what it shows.
    #[must_use]
    pub fn view(&self) -> &MainWindow {
        &self.window
    }

    /// Whether the packs are still being read, for a test that waits for them.
    #[must_use]
    pub fn is_reading(&self) -> bool {
        self.reading.get().is_some()
    }

    /// Takes the packs once they are read, while the window is open.
    fn wait_for_packs(self: &Rc<Self>, reworded: bool) {
        let waits = self.reading.replace(Some(reworded)).is_some();
        // The look that is due already finds what comes, whichever read it is.
        if !waits {
            self.look_for_packs(POLL);
        }
    }

    /// Looks for the packs in `wait`, and then less and less often: a folder on
    /// a share that stopped answering must not keep the processor awake.
    fn look_for_packs(self: &Rc<Self>, wait: Duration) {
        slint::Timer::single_shot(
            wait,
            on(self, move |open| {
                if !open.is_open() {
                    return;
                }
                let Some(library) = open.main.reader.arrived() else {
                    open.look_for_packs((wait * 2).min(SELDOM));
                    return;
                };
                let reworded = open.reading.take().unwrap_or(false);
                let changed = open.values.read_again(library, reworded);
                // Nobody sees them now, and turning to them draws them whole.
                if open.window.get_page() != Page::Values {
                    return;
                }
                open.draw(changed);
                if changed.list {
                    open.shown().look_there(&open.window);
                }
            }),
        );
    }

    fn reword(&self) {
        main_words::say_in(&self.window);
        // A sentence said in the language before is not translated.
        self.say("", SaidKind::Info);
        if let Some(generators) = self.generators.get() {
            let changed = generators.reword();
            if self.window.get_page() == Page::Generators {
                self.draw(changed);
            }
        }
    }

    /// The pack in use, the value typed next and the ones used lately, as the
    /// worker has just left them. A page nobody sees now is told too: turning to
    /// it draws it whole.
    fn told(&self) {
        let now = in_use_now(&self.main.wiring.in_use);
        let values = self.values.told(&now);
        let generators = self.generators.get().map(|page| page.told(&now));
        let changed = match self.window.get_page() {
            Page::Generators => generators.unwrap_or_default(),
            _ => values,
        };
        self.draw(changed);
    }

    /// The page that is shown.
    fn shown(&self) -> &dyn Shown {
        match self.window.get_page() {
            Page::Generators => self.generators(),
            _ => &self.values,
        }
    }

    fn generators(&self) -> &Generators {
        self.generators.get_or_init(|| {
            let now = generators::now_of(&in_use_now(&self.main.wiring.in_use));
            Generators::on(&self.window, GeneratorsPage::new(now))
        })
    }

    /// Turns to a page of this window, as it was left.
    fn show_page(&self, page: Page) {
        if self.window.get_page() == page {
            return;
        }
        self.window.set_page(page);
        // Whatever of the page before had the keyboard went away with it.
        self.window.invoke_focus_keys();
        self.window.set_at_list(false);
        self.draw(Changed::ALL);
        self.shown().look_there(&self.window);
        if page == Page::Generators {
            generators::to_form(&self.window);
        }
    }

    /// A sentence at the bottom of the window, in place of the one before.
    fn say(&self, line: &str, kind: SaidKind) {
        self.window.set_said(line.into());
        self.window.set_said_kind(kind);
    }

    fn draw(&self, changed: Changed) {
        self.shown().draw(&self.window, &self.side, changed);
    }

    /// Draws what a key did, with the line the arrows stand on in sight - and,
    /// where the list and the page take turns, the one of the two they are in.
    fn moved(&self, changed: Changed) {
        self.draw(changed);
        let page = self.shown();
        if self.window.get_one_column() {
            self.window.set_at_list(page.in_list(&self.window));
        }
        page.look_there(&self.window);
    }

    /// One key press anywhere in the window. The answer says whether it was
    /// used.
    fn press(&self, press: KeyPress<'_>) -> bool {
        match asked(press) {
            Asks::Escape => self.escape(),
            Asks::Enter => self.enter(),
            Asks::Search => self.to_search(),
            Asks::Turn(page) => self.turn_to(page),
            Asks::Step(step) => {
                let changed = self.shown().step(&self.window, step);
                self.moved(changed);
            }
            Asks::Other => {
                // A letter a line of the page did not want is not a search.
                if !self.window.get_keys_free() && self.window.get_page() != Page::Values {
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

    /// Escape goes back one step at a time: out of the search first, then out
    /// of the window.
    fn escape(&self) {
        if self.shown().wipe() {
            self.moved(Changed::ALL);
        } else {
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
    fn ask_here(&self, command: Option<Command>) {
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
        self.window.set_at_list(true);
        self.window.invoke_focus_keys();
        self.draw(self.shown().to_list());
    }

    fn pick(&self, row: i32) {
        if let Ok(row) = usize::try_from(row) {
            let changed = self.shown().pick(&self.window, row);
            self.draw(changed);
        }
    }

    fn wipe(&self) {
        if self.shown().wipe() {
            self.draw(Changed::ALL);
            self.shown().look_there(&self.window);
        }
    }

    /// One of the pages at the left edge. Those that are windows of their own
    /// still open there.
    fn turn_to(&self, page: Page) {
        match page {
            Page::Values | Page::Generators => self.show_page(page),
            Page::Tools => self.go(Elsewhere::Tools),
            Page::Settings => self.go(Elsewhere::Settings),
            Page::Help => self.go(Elsewhere::Help),
        }
    }

    fn go(&self, to: Elsewhere) {
        if let Some(line) = (self.main.wiring.go)(to) {
            self.say(&line, SaidKind::Bad);
        }
    }

    /// The small window is all the person wants to see now.
    fn to_small(&self) {
        self.close();
        self.go(Elsewhere::SmallWindow);
    }
}

impl InTheWay for Main {
    fn at_a_send(&self) -> AtASend {
        match self.window() {
            None => AtASend::Closed,
            Some(open) if open.has_keyboard() => AtASend::Holds,
            Some(_) => AtASend::Away,
        }
    }

    /// The keyboard goes back and the window stays (the module header).
    fn stand_aside(&self) -> bool {
        self.window()
            .is_none_or(|open| open.field_known.get() && open.give_back().is_ok())
    }
}
