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

mod acting;
mod early;
pub mod folders;
pub mod generators;
pub mod help;
mod holding;
mod keys;
pub mod pages;
mod reading;
pub mod settings;
pub mod shortcuts;
mod standing;
pub mod start;
pub mod tools;
mod topics;
pub mod values;
mod wire;

use std::cell::{Cell, OnceCell, RefCell};
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Duration;

use nkb_adapters::generators_page::GeneratorsPage;
use nkb_adapters::help_page::HelpTopic;
use nkb_adapters::i18n::{self, Environment, Startup};
use nkb_adapters::page::Changed;
use nkb_adapters::settings_page::{Chosen, Topic};
use nkb_adapters::tools_page::Kept;
use nkb_adapters::values_page::{Library, ValuesPage};
use nkb_adapters::{PackFolders, SettingsFile, SystemClock};
use nkb_app::Clock as _;
use nkb_app::ports::ClipboardReader;
use nkb_core::screens::Point;
use slint::ComponentHandle;

use crate::callbacks::on;
use crate::dress::{Look, dress};
use crate::focus::POLL;
use crate::folder_system::FolderSystem;
use crate::keyboard::Keyboard;
use crate::live::{Command, InUse, MainNews, in_use_now};
use crate::look::{MainWindow, Page, SaidKind};
use crate::main_words;
use crate::title_bar::made_for;
use crate::web_pages::Online;
use crate::window_keys::SystemKeys;
use early::Early;
use folders::Folders;
use generators::Generators;
use help::Help;
use pages::{Shown, Side};
pub use reading::LIST_WAIT;
use reading::Reader;
use settings::Settings;
use standing::Left;
use start::Start;
use tools::{PASTE_WAIT, Tools};
use values::Values;

/// How long after the window has gone its memory is given back: the toolkit
/// lets go of the last of it a few turns of the event loop later.
pub(crate) const SETTLED: Duration = Duration::from_millis(200);

/// How often at the least an open window looks whether its packs have been
/// read.
const SELDOM: Duration = Duration::from_millis(250);

/// What a person asks for in this window that is somewhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elsewhere {
    /// The small window, which is on the screen all the time unless it was
    /// minimized.
    SmallWindow,
    /// A page in the browser.
    Web(Online),
}

/// Where in this window an opening leads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    Page(Page),
    /// A topic of the settings.
    Setting(Topic),
    /// A topic of the help.
    Help(HelpTopic),
}

/// What this window needs from the rest of the program.
pub struct Wiring {
    pub keyboard: Box<dyn Keyboard>,
    pub commands: Sender<Command>,
    pub in_use: InUse,
    /// Which keys are held, for a new shortcut.
    pub keys: Box<dyn SystemKeys>,
    /// Read for a paste into a box of a tool, and for nothing else.
    pub clipboard: Arc<dyn ClipboardReader>,
    /// The settings file: where it is, and what it says of AI assistants.
    pub store: SettingsFile,
    /// The system's window for choosing a folder, and its file manager.
    pub system: Box<dyn FolderSystem>,
    /// Says every word of the program's other windows again.
    pub reword: Box<dyn Fn()>,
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

/// What stays of the main window between its openings, and the window while it
/// is open.
pub struct Main {
    wiring: Wiring,
    /// How the windows look and speak, as the person chose. Shared with the page
    /// that shows it.
    chosen: Rc<RefCell<Chosen>>,
    /// Where packs come from besides the program. Shared the same way.
    folders: Rc<Folders>,
    left: Cell<Left>,
    /// The texts in the boxes of the tools (`tools_page`).
    kept: RefCell<Kept>,
    reader: Reader,
    paste_wait: Cell<Duration>,
    /// What shows the small window, until the start page has been left (`start`).
    appear: RefCell<Option<Box<dyn FnOnce()>>>,
    open: RefCell<Option<Rc<Open>>>,
}

impl Main {
    /// Nothing on the screen yet - and registered as the one the worker's
    /// answers find.
    #[must_use]
    pub fn new(wiring: Wiring, chosen: Chosen, folders: PackFolders) -> Rc<Self> {
        let main = Rc::new(Self {
            wiring,
            chosen: Rc::new(RefCell::new(chosen)),
            folders: Rc::new(Folders::new(folders)),
            left: Cell::default(),
            kept: RefCell::default(),
            reader: Reader::default(),
            paste_wait: Cell::new(PASTE_WAIT),
            appear: RefCell::new(None),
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
        self.open_at(Place::Page(Page::Values));
    }

    /// [`Self::open`] somewhere else.
    pub fn open_at(self: &Rc<Self>, place: Place) {
        if let Some(open) = self.window() {
            open.come_back(place);
            return;
        }
        // Before the window is there: afterwards the answer is the window.
        let keyboard = &self.wiring.keyboard;
        keyboard.remember();
        let early = Early::take(keyboard.as_ref());
        let meanwhile = early.as_ref().and_then(Early::handle);
        // Read while the window is being made.
        self.reader.begin(&self.folders.now());
        match Open::on_screen(self, early, place) {
            Ok(open) => {
                *self.open.borrow_mut() = Some(Rc::clone(&open));
                open.take_keyboard();
            }
            Err(error) => {
                if meanwhile.is_some() {
                    self.back_from(meanwhile);
                }
                (self.wiring.say)(i18n::startup_failure(
                    Startup::WindowFailed,
                    &error.to_string(),
                ));
                self.show_small();
            }
        }
    }

    /// The keyboard back to the field from the small window, which had it for a
    /// main window that did not come.
    fn back_from(&self, small: Option<u64>) {
        if let Err(reason) = self.wiring.keyboard.give_back(small) {
            (self.wiring.say)(i18n::environment(Environment::FocusNotReturned, &reason));
        }
    }

    /// Closes the window, when it is open, because the small one closes and the
    /// program with it. Nobody has left a start page that is still there: the next
    /// start opens on it again.
    pub fn close(&self) {
        self.appear.take();
        if let Some(open) = self.window() {
            open.close();
        }
    }

    /// How a window looks now. Asked at every use: the system may have turned
    /// high contrast on since.
    fn look(&self) -> Look {
        Look::of(&self.chosen.borrow())
    }

    /// Puts a look chosen just now on the window.
    fn dress_again(&self) {
        if let Some(open) = self.window() {
            dress(&open.window, self.look());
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
            self.reader.begin_anew(&self.folders.now());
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
            MainNews::Typed { name, breaks } => open.arrived(name, breaks),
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

    /// Makes a paste wait `wait` for the clipboard instead of [`PASTE_WAIT`] - for
    /// a test, whose build may be slower than that.
    pub fn set_paste_wait(&self, wait: Duration) {
        self.paste_wait.set(wait);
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
    start: OnceCell<Start>,
    /// Made when somebody turns to it.
    generators: OnceCell<Generators>,
    tools: OnceCell<Tools>,
    settings: OnceCell<Settings>,
    help: OnceCell<Help>,
    /// The page the help was asked for on, while it is shown for that.
    helped_on: Cell<Option<Page>>,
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
    /// The window was asked for and has not taken the keyboard yet.
    coming: Cell<bool>,
    /// The keyboard can go back to the field it came from: it came from another
    /// program, and nobody has been anywhere else since.
    field_known: Cell<bool>,
    /// What could not be read of the packs, until a person closes the sentence.
    left_out: RefCell<String>,
    /// The things of a drop, while they come.
    dropped: RefCell<Vec<PathBuf>>,
}

impl Open {
    /// The window made, filled, put in its place and shown.
    fn on_screen(
        main: &Rc<Main>,
        early: Option<Early>,
        place: Place,
    ) -> Result<Rc<Self>, slint::PlatformError> {
        let look = main.look();
        let window = made_for(&look.theme, MainWindow::new)?;
        dress(&window, look);
        window.set_collapsed(main.chosen.borrow().sidebar_collapsed);
        main_words::say_in(&window);
        let now = values::now_of(&in_use_now(&main.wiring.in_use));
        let read = main.reader.first();
        let late = read.is_none();
        let library = match read {
            Some((library, held)) => {
                main.folders.found(held);
                library
            }
            None => Library::being_read(SystemClock.today()),
        };
        let side = Side::on(&window);
        let values = Values::on(&window, ValuesPage::new(library, now));
        values.draw(&window, &side, Changed::ALL);
        values.look_there(&window);
        let open = Rc::new(Self {
            window,
            main: Rc::clone(main),
            side,
            values,
            start: OnceCell::new(),
            generators: OnceCell::new(),
            tools: OnceCell::new(),
            settings: OnceCell::new(),
            help: OnceCell::new(),
            helped_on: Cell::new(None),
            reading: Cell::new(None),
            placed: Cell::new(None),
            closed: Cell::new(false),
            holds: Cell::new(early.is_some()),
            early: RefCell::new(early),
            coming: Cell::new(false),
            field_known: Cell::new(main.wiring.keyboard.remembers_a_field()),
            left_out: RefCell::default(),
            dropped: RefCell::default(),
        });
        wire::wire(&open);
        open.say_left_out();
        if late {
            open.wait_for_packs(false);
        }
        open.show_place(place);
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
        let waiting = self.reading.get();
        // Two reasons to read may meet: the packs that come are in other words
        // when one of the two said so.
        self.reading.set(Some(reworded || waiting.unwrap_or(false)));
        // The look that is due already finds what comes, whichever read it is.
        if waiting.is_none() {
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
                let Some((library, held)) = open.main.reader.arrived() else {
                    open.look_for_packs((wait * 2).min(SELDOM));
                    return;
                };
                let reworded = open.reading.take().unwrap_or(false);
                let changed = open.values.read_again(library, reworded);
                open.say_left_out();
                open.main.folders.found(held);
                open.draw_folders();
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
        self.left_out.take();
        self.say("", SaidKind::Info);
        let generators = self.generators.get().map(Generators::reword);
        let tools = self.tools.get().map(Tools::reword);
        let settings = (self.settings.get()).map(|page| page.reword(&self.window));
        let help = self.help.get().map(Help::reword);
        let changed = match self.window.get_page() {
            Page::Generators => generators,
            Page::Tools => tools,
            Page::Settings => settings,
            Page::Help => help,
            Page::Start => Some(Changed::ALL),
            Page::Values => None,
        };
        self.draw(changed.unwrap_or_default());
    }

    /// The pack in use, the value typed next and the ones used lately, as the
    /// worker has just left them. A page nobody sees now is told too: turning to
    /// it draws it whole.
    fn told(&self) {
        let now = in_use_now(&self.main.wiring.in_use);
        let values = self.values.told(&now);
        let generators = self.generators.get().map(|page| page.told(&now));
        let help = self.help.get().map(|page| page.told(&now));
        let start = self.start.get().map(|page| page.told(&now));
        let changed = match self.window.get_page() {
            Page::Generators => generators.unwrap_or_default(),
            Page::Help => help.unwrap_or_default(),
            Page::Start => start.unwrap_or_default(),
            Page::Tools | Page::Settings => Changed::NOTHING,
            Page::Values => values,
        };
        self.draw(changed);
    }

    /// The page that is shown.
    fn shown(&self) -> &dyn Shown {
        match self.window.get_page() {
            Page::Generators => self.generators(),
            Page::Tools => self.tools(),
            Page::Settings => self.settings(),
            Page::Help => self.help(),
            Page::Start => self.start_page(),
            Page::Values => &self.values,
        }
    }

    fn tools(&self) -> &Tools {
        self.tools
            .get_or_init(|| Tools::on(&self.window, self.main.kept.take()))
    }

    fn generators(&self) -> &Generators {
        self.generators.get_or_init(|| {
            let now = generators::now_of(&in_use_now(&self.main.wiring.in_use));
            Generators::on(&self.window, GeneratorsPage::new(now))
        })
    }

    /// Goes to a page, or to a part of one.
    fn show_place(&self, place: Place) {
        match place {
            Place::Page(page) => self.show_page(page),
            Place::Setting(topic) => self.show_topic(topic),
            Place::Help(topic) => self.show_help(topic),
        }
    }

    /// Turns to a page of this window, as it was left.
    fn show_page(&self, page: Page) {
        self.helped_on.set(None);
        let from = self.window.get_page();
        if from == page {
            return;
        }
        self.window.set_page(page);
        // Whatever of the page before had the keyboard went away with it.
        self.window.invoke_focus_keys();
        self.window.set_at_list(false);
        self.draw(Changed::ALL);
        self.shown().look_there(&self.window);
        self.shown().start(&self.window);
        if from == Page::Start {
            self.leave_start();
        }
    }

    /// Turns to a page where another topic is shown now, `changed` by that.
    fn turn_with(&self, page: Page, changed: Changed) {
        if self.window.get_page() == page {
            // What the topic before had the keyboard in, if anything, is gone.
            self.window.invoke_focus_keys();
            self.moved(changed);
        } else {
            self.show_page(page);
        }
    }

    /// A sentence at the bottom of the window, in place of the one before. With
    /// none, what could not be read of the packs stands there again: a pack that
    /// is missing from the list is missing until somebody mends it.
    fn say(&self, line: &str, kind: SaidKind) {
        let (line, kind) = if line.is_empty() {
            (self.left_out.borrow().as_str().into(), SaidKind::Warn)
        } else {
            (line.into(), kind)
        };
        self.window.set_said(line);
        self.window.set_said_kind(kind);
    }

    /// Says what could not be read of the packs - now, or once the sentence that
    /// stands there has been closed.
    fn say_left_out(&self) {
        let before = self.left_out.replace(self.values.left_out());
        let said = self.window.get_said();
        if said.is_empty() || said == before.as_str() {
            self.say("", SaidKind::Info);
        }
    }

    /// A person closed the sentence.
    fn said_read(&self) {
        if self.window.get_said() == self.left_out.borrow().as_str() {
            self.left_out.take();
        }
        self.say("", SaidKind::Info);
    }

    fn draw(&self, changed: Changed) {
        self.shown().draw(&self.window, &self.side, changed);
        if changed.page {
            self.ask_for_shortcuts();
            self.look_into_folders();
        }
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
}
