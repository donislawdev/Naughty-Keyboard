//! The page of the folders packs come from, on the main window (`D173`,
//! `D175`): what `folders_page` decided, moved into what the view draws, and
//! what its buttons and a dropped folder do.
//!
//! # Who looks into the folders
//!
//! The thread that reads the packs for the list (`reading`): what a folder holds
//! is known from the same look, so the page and the list never disagree, and a
//! share that does not answer holds up nobody here. It looks again when a person
//! turns to the page, when they come back to the window - they may have put a
//! pack there meanwhile - and when the folders change. Only the making of the own
//! folder is done here: it stands beside the settings file, which this thread
//! reads too.
//!
//! # Who chooses the team folder
//!
//! The worker. It looks at the folder, uses it, saves it, and says what came of
//! it (`live/folders.rs`): one place writes the settings. The answer comes also
//! when the window is gone by then, and the small one says it.
//!
//! # A folder can be dropped on the window
//!
//! On this page. Dropped on another one it would change a setting the person is
//! not looking at, so there it changes nothing, and the window says where to
//! drop it.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use nkb_adapters::folders_page::{Held, PackPlace, own_place, team_place};
use nkb_adapters::i18n::{self, FoldersLabel};
use nkb_adapters::settings_page::Topic;
use nkb_adapters::system_folders::{PickError, PickRequest, Picked, ShowError};
use nkb_adapters::{FolderHolds, PackFolders};
use slint::{ComponentHandle as _, Timer};

use super::{MAIN, Main, Open};
use crate::callbacks::on;
use crate::focus::window_handle;
use crate::live::{Command, TeamChange, TeamFolderNews};
use crate::look::{MainWindow, PackFolder, Page, SaidKind, SettingsData};

/// How long the things of one drop are gathered. The system hands them over one
/// by one, all at once.
const ONE_DROP: Duration = Duration::from_millis(50);

/// The folders of this run, and what is under way with them. Kept by [`Main`],
/// which outlives the window.
pub struct Folders {
    now: RefCell<PackFolders>,
    held: Cell<Held>,
    /// The system's window for choosing a folder is open.
    choosing: Cell<bool>,
    /// A drop held more than the one thing that was taken, which is said with
    /// what came of that one.
    more: Cell<bool>,
}

impl Folders {
    /// Nothing known yet of what is in them.
    #[must_use]
    pub fn new(folders: PackFolders) -> Self {
        Self {
            now: RefCell::new(folders),
            held: Cell::default(),
            choosing: Cell::new(false),
            more: Cell::new(false),
        }
    }

    pub(super) fn now(&self) -> PackFolders {
        self.now.borrow().clone()
    }

    /// What a look has just found in them.
    pub fn found(&self, held: Held) {
        self.held.set(held);
    }

    pub(super) fn is_choosing(&self) -> bool {
        self.choosing.get()
    }

    /// The window goes. The answer of the system's own is still taken when it
    /// comes, and another opening must not wait for one that never does.
    pub(super) fn stop_choosing(&self) {
        self.choosing.set(false);
    }

    /// The team's folder is another one now. What was found in the one before
    /// says nothing of it.
    fn change_team(&self, team: Option<PathBuf>) {
        self.now.replace_with(|now| now.with_team(team));
        self.held.set(Held {
            team: None,
            ..self.held.get()
        });
    }

    pub fn draw(&self, window: &MainWindow) {
        let now = self.now.borrow();
        let held = self.held.get();
        let data = window.global::<SettingsData<'_>>();
        data.set_own_folder(shown(own_place(&now, held)));
        data.set_team_folder(shown(team_place(&now, held)));
        data.set_choosing(self.choosing.get());
    }
}

fn shown(place: PackPlace) -> PackFolder {
    PackFolder {
        path: place.path.into(),
        state: place.state.into(),
        fault: place.fault,
        open: place.open.into(),
        opens: place.opens,
        chosen: place.chosen,
    }
}

impl Open {
    /// Whether a person sees the folders now.
    pub(super) fn folders_shown(&self) -> bool {
        self.window.get_page() == Page::Settings && self.settings().topic() == Topic::Packs
    }

    /// Draws the folders again, where they are what is shown.
    pub(super) fn draw_folders(&self) {
        if self.folders_shown() {
            self.main.folders.draw(&self.window);
        }
    }

    /// Looks into the folders again, where they are what is shown. A window that
    /// is still being made shows what its own look at the packs found.
    pub(super) fn look_into_folders(&self) {
        if self.folders_shown()
            && let Some(open) = self.main.window()
        {
            self.main.reader.begin(&self.main.folders.now());
            open.wait_for_packs(false);
        }
    }

    /// The folder of a person's own packs in the file manager, made first when it
    /// is not there yet.
    pub(super) fn open_own_folder(&self) {
        let folders = self.main.folders.now();
        let Ok(own) = folders.own() else {
            return;
        };
        if let Err(error) = folders.make_own() {
            self.say(&i18n::own_folder_not_made(&error, own), SaidKind::Bad);
            return;
        }
        self.look_into_folders();
        self.main.show_folder(own);
    }

    pub(super) fn open_team_folder(&self) {
        if let Ok(team) = self.main.folders.now().team() {
            self.main.show_folder(team);
        }
    }

    /// Shows the system's window for choosing the team folder. It opens in the
    /// one used now when that could be read: a share that does not answer would
    /// hold the system's window before it shows.
    pub(super) fn choose_folder(&self) {
        let folders = &self.main.folders;
        if folders.choosing.replace(true) {
            return;
        }
        let read = matches!(folders.held.get().team, Some(FolderHolds::Packs { .. }));
        let start = (folders.now().team().ok())
            .filter(|_| read)
            .map(Path::to_path_buf);
        self.say(i18n::folders_label(FoldersLabel::Picking), SaidKind::Info);
        self.draw_folders();
        self.main.wiring.system.pick(
            PickRequest {
                title: i18n::folders_label(FoldersLabel::PickerTitle).to_owned(),
                start,
                owner: window_handle(self.window.window()),
            },
            Box::new(|answer| on_the_main(move |main| main.folder_chosen(answer))),
        );
    }

    /// Asks the worker to use `folder` as the team's, or none.
    pub(super) fn use_folder(&self, folder: Option<PathBuf>, more: bool) {
        self.main.folders.more.set(more);
        self.ask_here(Some(Command::TeamFolder(folder)));
    }

    /// Something is dragged over the window, or no longer.
    pub fn dragged(&self, over: bool) {
        self.window
            .global::<SettingsData<'_>>()
            .set_dropping(over && !self.main.folders.is_choosing());
    }

    /// One thing dropped on the window.
    pub fn dropped(self: &Rc<Self>, thing: PathBuf) {
        self.dragged(false);
        self.dropped.borrow_mut().push(thing);
        if self.dropped.borrow().len() == 1 {
            Timer::single_shot(ONE_DROP, on(self, |open| open.take_drop()));
        }
    }

    /// Everything of the drop is here: the first of it is the folder.
    fn take_drop(&self) {
        let mut things = self.dropped.take().into_iter();
        let Some(folder) = things.next() else {
            return;
        };
        if !self.folders_shown() {
            let line = i18n::folders_label(FoldersLabel::DropElsewhere);
            self.say(line, SaidKind::Warn);
        } else if !self.main.folders.is_choosing() {
            self.use_folder(Some(folder), things.next().is_some());
        }
    }
}

/// Runs `then` with the main window's keeper on the main thread, from any
/// thread. Dropped when the event loop is gone, for the reason `live::show`
/// gives.
fn on_the_main(then: impl FnOnce(&Main) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(main) = MAIN.with(|slot| slot.borrow().upgrade()) {
            then(&main);
        }
    });
}

/// Hands the worker's answer about the team folder to the window, on the main
/// thread.
pub(crate) fn hear(news: TeamFolderNews) {
    if let Some(main) = MAIN.with(|slot| slot.borrow().upgrade()) {
        main.heard_of_folders(news);
    }
}

impl Main {
    /// The answer of the system's window for choosing a folder.
    pub fn folder_chosen(&self, answer: Result<Picked, PickError>) {
        self.folders.stop_choosing();
        if let Some(open) = self.window() {
            // That the other window is open is no longer true.
            open.say("", SaidKind::Info);
            open.draw_folders();
        }
        match answer {
            Ok(Picked::Folder(folder)) => {
                self.folders.more.set(false);
                // The worker is gone only when the small window has said so.
                let _ = self.wiring.commands.send(Command::TeamFolder(Some(folder)));
            }
            Ok(Picked::Cancelled) => {}
            Err(error) => self.tell(&i18n::folder_window_failed(
                &error,
                self.wiring.store.path(),
            )),
        }
    }

    /// The worker's answer about the team folder.
    pub fn heard_of_folders(&self, news: TeamFolderNews) {
        let TeamFolderNews {
            team,
            change,
            mut said,
        } = news;
        if change != TeamChange::Refused {
            self.folders.change_team(team);
        }
        if self.folders.more.take() {
            // Before the answer, which may end with a path.
            let rest = i18n::folders_label(FoldersLabel::OnlyFirstDropped);
            said = format!("{rest} {said}");
        }
        let Some(open) = self.window() else {
            (self.wiring.say)(said);
            return;
        };
        let kind = match change {
            TeamChange::Saved => SaidKind::Good,
            TeamChange::UntilClosed => SaidKind::Warn,
            TeamChange::Refused => SaidKind::Bad,
        };
        open.say(&said, kind);
        open.draw_folders();
        self.read_anew(false);
    }

    /// Shows `folder` in the file manager. One that opened says nothing.
    pub(super) fn show_folder(&self, folder: &Path) {
        let named = folder.to_path_buf();
        self.wiring
            .system
            .show(folder, Box::new(move |answer| folder_shown(answer, named)));
    }
}

/// What the file manager answered for `folder`, from a thread of its own.
fn folder_shown(answer: Result<(), ShowError>, folder: PathBuf) {
    if let Err(error) = answer {
        on_the_main(move |main| main.tell(&i18n::file_manager_failed(&error, &folder)));
    }
}
