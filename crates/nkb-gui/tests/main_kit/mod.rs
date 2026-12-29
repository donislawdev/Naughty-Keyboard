//! The main window with stand-ins for all it is wired to, for the tests of its
//! pages: a keyboard that records, a worker that is a channel, and a clipboard
//! that holds what a test put there - a test must never touch the owner's.
//!
//! Lives in a subdirectory so that Cargo treats it as a module rather than as a
//! test binary of its own, like `offscreen`.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nkb_adapters::PackFolders;
use nkb_adapters::theme::theme_named;
use nkb_app::ports::{ClipboardReader, PasteError};
use nkb_core::inspect::Item;
use nkb_gui::dress::Look;
use nkb_gui::live::{self, Command, InUseNow};
use nkb_gui::main_window::{Elsewhere, Main, Open, Wiring};
use slint::platform::software_renderer::MinimalSoftwareWindow;

use crate::keyboard::{Recorded, StandIn};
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

/// The main window with a keyboard that records, a worker that is a channel and
/// the packs the program carries, on the pack `whitespace`.
pub struct Kit {
    pub main: Rc<Main>,
    pub keyboard: Rc<Recorded>,
    pub commands: mpsc::Receiver<Command>,
    pub in_use: live::InUse,
    pub clipboard: Arc<Clipboard>,
    /// What the small window was asked to say.
    pub said: Rc<RefCell<Vec<String>>>,
    pub went: Rc<RefCell<Vec<Elsewhere>>>,
    /// What the next way elsewhere answers with.
    pub refusal: Rc<RefCell<Option<String>>>,
}

pub fn kit() -> Kit {
    kit_with(PackFolders::none())
}

pub fn kit_with(folders: PackFolders) -> Kit {
    let keyboard = Rc::new(Recorded::default());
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
    let main = Main::new(
        Wiring {
            keyboard: Box::new(StandIn(Rc::clone(&keyboard))),
            commands: asks,
            in_use: Arc::clone(&in_use),
            folders: Rc::new(RefCell::new(folders)),
            clipboard: Arc::clone(&clipboard) as Arc<dyn ClipboardReader>,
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
        Look::usual(*theme_named("dark").expect("a theme of the table")),
    );
    // The list with the window, however slow the build that reads it.
    main.set_list_wait(Duration::from_secs(60));
    // A paste at once, for the same reason.
    main.set_paste_wait(Duration::from_secs(60));
    Kit {
        main,
        keyboard,
        commands,
        in_use,
        clipboard,
        said,
        went,
        refusal,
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
