//! The main window with stand-ins for all it is wired to, for the tests of its
//! pages: a keyboard that records, a worker that is a channel, a file manager
//! that writes down what it was asked, and a clipboard that holds what a test put
//! there - a test must never touch the owner's.
//!
//! Lives in a subdirectory so that Cargo treats it as a module rather than as a
//! test binary of its own, like `offscreen`.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nkb_adapters::settings_page::Chosen;
use nkb_adapters::system_folders::{PickAnswer, PickRequest, ShowAnswer};
use nkb_adapters::{PackFolders, SettingsFile};
use nkb_app::ports::{ClipboardReader, PasteError};
use nkb_core::inspect::Item;
use nkb_gui::folder_system::FolderSystem;
use nkb_gui::live::{self, Command, InUseNow};
use nkb_gui::main_window::{Elsewhere, Main, Open, Wiring};
use slint::platform::software_renderer::MinimalSoftwareWindow;

use crate::keyboard::{Held, HeldKeys, Recorded, StandIn};
use crate::offscreen;

/// What a read of the clipboard brings.
pub type Read = Result<Vec<Item>, PasteError>;

/// The clipboard of a test: what each read brings, in turn, and how much each
/// asked for. A read may wait until the test answers it.
#[derive(Default)]
pub struct Clipboard {
    answers: Mutex<VecDeque<Read>>,
    held: Mutex<Option<Receiver<Read>>>,
    reads: Mutex<Vec<usize>>,
}

impl Clipboard {
    /// The next read brings `read`.
    pub fn holds(&self, read: Read) {
        self.answers.lock().expect("answers").push_back(read);
    }

    /// The next read waits for what `answer` sends.
    pub fn waits_for(&self, answer: Receiver<Read>) {
        *self.held.lock().expect("held") = Some(answer);
    }

    /// How many characters each read asked for at the most.
    pub fn reads(&self) -> Vec<usize> {
        self.reads.lock().expect("reads").clone()
    }
}

impl ClipboardReader for Clipboard {
    fn read_text(&self, most: usize) -> Read {
        self.reads.lock().expect("reads").push(most);
        let held = self.held.lock().expect("held").take();
        if let Some(answer) = held {
            return answer.recv().unwrap_or(Err(PasteError::NoText));
        }
        self.answers
            .lock()
            .expect("answers")
            .pop_front()
            .unwrap_or(Err(PasteError::NoText))
    }
}

/// The system's window for choosing a folder and its file manager, writing down
/// what they were asked. Their answers are a test's to give.
#[derive(Default)]
pub struct Asked {
    /// The folders the file manager was to show.
    pub shown: RefCell<Vec<PathBuf>>,
    /// The folders the window for choosing one was to open in.
    pub picks: RefCell<Vec<Option<PathBuf>>>,
}

struct Recording(Rc<Asked>);

impl FolderSystem for Recording {
    fn pick(&self, request: PickRequest, _answer: PickAnswer) {
        self.0.picks.borrow_mut().push(request.start);
    }
    fn show(&self, folder: &Path, _answer: ShowAnswer) {
        self.0.shown.borrow_mut().push(folder.to_path_buf());
    }
}

/// What a kit begins with. As it is, nothing is remembered from before.
pub struct Start {
    pub folders: PackFolders,
    pub store: SettingsFile,
    pub chosen: Chosen,
}

impl Default for Start {
    fn default() -> Self {
        Self {
            folders: PackFolders::none(),
            store: SettingsFile::at(
                std::env::temp_dir()
                    .join("nkb-kit-not-made")
                    .join("settings.toml"),
            ),
            chosen: Chosen::default(),
        }
    }
}

/// The main window with a keyboard that records, a worker that is a channel and
/// the packs the program carries, on the pack `whitespace`.
pub struct Kit {
    pub main: Rc<Main>,
    pub keyboard: Rc<Recorded>,
    pub keys: Rc<Held>,
    pub commands: mpsc::Receiver<Command>,
    pub in_use: live::InUse,
    pub clipboard: Arc<Clipboard>,
    /// What the small window was asked to say.
    pub said: Rc<RefCell<Vec<String>>>,
    pub went: Rc<RefCell<Vec<Elsewhere>>>,
    /// What the next way elsewhere answers with.
    pub refusal: Rc<RefCell<Option<String>>>,
    /// What the system was asked about folders.
    pub system: Rc<Asked>,
    /// How many times the other windows were told of another language.
    pub reworded: Rc<Cell<usize>>,
}

pub fn kit() -> Kit {
    kit_from(Start::default())
}

pub fn kit_with(folders: PackFolders) -> Kit {
    kit_from(Start {
        folders,
        ..Start::default()
    })
}

pub fn kit_from(start: Start) -> Kit {
    let keyboard = Rc::new(Recorded::default());
    let keys = Rc::<Held>::default();
    let (asks, commands) = mpsc::channel();
    let in_use = live::in_use();
    *in_use.lock().expect("a fresh lock") = InUseNow {
        pack: Some(String::from("whitespace")),
        pack_name: Some(String::from("Whitespace")),
        next: Some(String::from("leading-space")),
        ..InUseNow::default()
    };
    let said: Rc<RefCell<Vec<String>>> = Rc::default();
    let went: Rc<RefCell<Vec<Elsewhere>>> = Rc::default();
    let refusal: Rc<RefCell<Option<String>>> = Rc::default();
    let clipboard = Arc::<Clipboard>::default();
    let system: Rc<Asked> = Rc::default();
    let reworded: Rc<Cell<usize>> = Rc::default();
    let main = Main::new(
        Wiring {
            keyboard: Box::new(StandIn(Rc::clone(&keyboard))),
            commands: asks,
            in_use: Arc::clone(&in_use),
            keys: Box::new(HeldKeys(Rc::clone(&keys))),
            clipboard: Arc::clone(&clipboard) as Arc<dyn ClipboardReader>,
            store: start.store,
            system: Box::new(Recording(Rc::clone(&system))),
            reword: Box::new({
                let reworded = Rc::clone(&reworded);
                move || reworded.set(reworded.get() + 1)
            }),
            say: Box::new({
                let said = Rc::clone(&said);
                move |line| said.borrow_mut().push(line)
            }),
            go: Box::new({
                let went = Rc::clone(&went);
                let refusal = Rc::clone(&refusal);
                move |to| {
                    went.borrow_mut().push(to);
                    refusal.borrow_mut().take()
                }
            }),
        },
        start.chosen,
        start.folders,
    );
    // The list with the window, however slow the build that reads it.
    main.set_list_wait(Duration::from_secs(60));
    // A paste at once, for the same reason.
    main.set_paste_wait(Duration::from_secs(60));
    Kit {
        main,
        keyboard,
        keys,
        commands,
        in_use,
        clipboard,
        said,
        went,
        refusal,
        system,
        reworded,
    }
}

impl Kit {
    /// The window opened, as it is once the system gave it the keyboard.
    pub fn opened(&self) -> Rc<Open> {
        self.main.open();
        let open = self.main.window().expect("the window is open");
        open.take_with(None);
        let _ = self.keyboard.taken();
        open
    }

    pub fn asked(&self) -> Vec<Command> {
        self.commands.try_iter().collect()
    }
}

/// What the event loop does for a person who waits until `done`.
pub fn wait_until(done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < Duration::from_secs(30), "it never came");
        std::thread::sleep(Duration::from_millis(5));
        slint::platform::update_timers_and_animations();
    }
}

/// Lets the toolkit run what follows a change - the keyboard put in a line.
pub fn settle(surface: &Rc<MinimalSoftwareWindow>) {
    slint::platform::update_timers_and_animations();
    let _ = offscreen::draw(surface, 1240, 760);
    slint::platform::update_timers_and_animations();
}
