//! The windows the palette opens on request, made and wired together.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use nkb_adapters::SettingsFile;
use slint::{ComponentHandle, Weak};

use super::palette::{self, say_in};
use crate::about::About;
use crate::dress::Look;
use crate::keyboard::SystemKeyboard;
use crate::live::{self, Command, InUse, SettingsAtStart};
use crate::main_window::{self, Elsewhere, Main};
use crate::on_request::{InTheWay, Later, in_the_way_of_a_value};
use crate::pack_folders::{self, Folders, SharedFolders};
use crate::settings::{self, SettingsView};
use crate::shortcuts::Shortcuts;
use crate::tools::Tools;
use crate::{HeaderLinkKind, Palette, header_links, minimized};

/// Every window the palette opens on request.
///
/// The main window is made at every opening and gone once it closes. The others
/// are made at their first opening and kept from then on: a window holds what it
/// is drawn with from the moment it is made (R23, `D167`).
pub(super) struct Windows {
    main: Rc<Main>,
    /// The pack folders window (`D175`).
    pack_folders: Rc<Later<Folders>>,
    /// The one window the worker's answers about shortcuts are delivered to
    /// (`shortcuts::tell`), from the moment it is made.
    shortcuts: Rc<Later<Shortcuts>>,
    /// The About window (the owner's point 4).
    about: Rc<Later<About>>,
    /// The Tools window (`D207`).
    tools: Rc<Later<Tools>>,
    /// The Settings window (`D225`).
    settings: Rc<Later<SettingsView>>,
}

impl Windows {
    /// The windows of this run, each opened by the click or the shortcut that
    /// asks for it, and each asking the worker through `asks`.
    pub(super) fn wired(
        palette: &Palette,
        asks: &Sender<Command>,
        in_use: &InUse,
        store: &SettingsFile,
        at_start: &SettingsAtStart,
    ) -> Self {
        let folders: SharedFolders = Rc::new(RefCell::new(at_start.folders.clone()));
        let pack_folders = Folders::later(
            pack_folders::Wiring {
                commands: asks.clone(),
                folders: Rc::clone(&folders),
                settings_file: store.path().map(std::path::Path::to_path_buf),
            },
            say_in(palette),
        );
        let shortcuts = Shortcuts::later(asks.clone(), say_in(palette));
        let about = About::later(say_in(palette));
        let tools = Tools::later(say_in(palette));
        // What the main window opens includes the settings window, and that one
        // says the words of the main window again: the first of the two is
        // finished once the second is there.
        let opens_settings: OpensLater = Rc::default();
        let main = Main::new(
            main_window::Wiring {
                keyboard: Box::new(SystemKeyboard::default()),
                commands: asks.clone(),
                in_use: Arc::clone(in_use),
                folders,
                say: say_in(palette),
                go: Box::new(goes(
                    palette.as_weak(),
                    [
                        (Elsewhere::Folders, opens(&pack_folders)),
                        (Elsewhere::Tools, opens(&tools)),
                        (Elsewhere::Help, opens(&about)),
                    ],
                    Rc::clone(&opens_settings),
                )),
            },
            Look::of(at_start.kept.settings()),
        );
        let settings = SettingsView::later(
            settings::Wiring {
                commands: asks.clone(),
                store: store.clone(),
                chosen: at_start.kept.settings().language.clone(),
                reword: reword_all(
                    palette,
                    &main,
                    vec![
                        rewords(&pack_folders),
                        rewords(&shortcuts),
                        rewords(&about),
                        rewords(&tools),
                    ],
                ),
                open_shortcuts: opens(&shortcuts),
                open_folders: opens(&pack_folders),
            },
            say_in(palette),
        );
        *opens_settings.borrow_mut() = Some(opens(&settings));
        let windows = Self {
            main,
            pack_folders,
            shortcuts,
            about,
            tools,
            settings,
        };
        windows.open_from(palette, asks);
        windows.stand_aside_for_a_value();
        windows
    }

    /// Closes every one of them, with the palette.
    pub(super) fn close(&self) {
        self.main.close();
        self.shortcuts.close();
        self.about.close();
        self.tools.close();
        self.pack_folders.close();
        self.settings.close();
    }

    /// What on the palette opens which window: the name of the pack, the link
    /// under the two switches, and the links in the header (the owner's points
    /// of 2026-10-14) - two pages in the browser, and the Tools, About and
    /// Settings windows.
    fn open_from(&self, palette: &Palette, asks: &Sender<Command>) {
        palette.on_open_packs({
            let main = Rc::clone(&self.main);
            move || main.open()
        });
        live::wire_shortcut_links(
            palette,
            {
                let shortcuts = Rc::clone(&self.shortcuts);
                move || shortcuts.open()
            },
            asks,
        );
        palette.on_open_link({
            let about = Rc::clone(&self.about);
            let tools = Rc::clone(&self.tools);
            let settings = Rc::clone(&self.settings);
            let palette = palette.as_weak();
            move |link| match link {
                HeaderLinkKind::Settings => settings.open(),
                HeaderLinkKind::About => about.open(),
                HeaderLinkKind::Tools => tools.open(),
                HeaderLinkKind::SourceCode | HeaderLinkKind::Donate => {
                    if let Some(palette) = palette.upgrade() {
                        header_links::open_page(&palette, link);
                    }
                }
            }
        });
    }

    /// The windows a press that types a value has stand aside first, when they
    /// hold the keyboard, so the value goes to the field the tester was in and
    /// never into a window of ours (`OBS-269`). The folders window before the
    /// main one, which may have opened it and then has the keyboard after it.
    fn stand_aside_for_a_value(&self) {
        in_the_way_of_a_value(vec![
            Rc::clone(&self.pack_folders) as Rc<dyn InTheWay>,
            Rc::clone(&self.about) as _,
            Rc::clone(&self.tools) as _,
            Rc::clone(&self.settings) as _,
            Rc::clone(&self.main) as _,
        ]);
    }
}

/// What opens a window that is made after the one that asks for it.
type OpensLater = Rc<RefCell<Option<Box<dyn Fn()>>>>;

/// Where the main window's own buttons lead: to `windows`, to the settings, to a
/// page in the browser, or back to the small window. The answer is what to say
/// when it did not get there.
fn goes(
    palette: Weak<Palette>,
    windows: [(Elsewhere, Box<dyn Fn()>); 3],
    settings: OpensLater,
) -> impl Fn(Elsewhere) -> Option<String> {
    move |to| {
        match to {
            Elsewhere::GitHub => return header_links::opened(HeaderLinkKind::SourceCode).err(),
            Elsewhere::Donate => return header_links::opened(HeaderLinkKind::Donate).err(),
            Elsewhere::SmallWindow => {
                if let Some(palette) = palette.upgrade() {
                    minimized::bring_back(&palette);
                }
            }
            Elsewhere::Settings => {
                if let Some(open) = settings.borrow().as_ref() {
                    open();
                }
            }
            Elsewhere::Folders | Elsewhere::Tools | Elsewhere::Help => {
                if let Some((_, open)) = windows.iter().find(|(named, _)| *named == to) {
                    open();
                }
            }
        }
        None
    }
}

/// What opens `window` from another one.
fn opens<T: crate::on_request::Requested + 'static>(window: &Rc<Later<T>>) -> Box<dyn Fn()> {
    let window = Rc::clone(window);
    Box::new(move || window.open())
}

/// What says every word of `window` again (`D224`).
fn rewords<T: crate::on_request::Requested + 'static>(window: &Rc<Later<T>>) -> Box<dyn Fn()> {
    let window = Rc::clone(window);
    Box::new(move || window.reword())
}

/// What says every word of the palette, of the main window and of `others`
/// again, once the windows speak another language.
fn reword_all(palette: &Palette, main: &Rc<Main>, others: Vec<Box<dyn Fn()>>) -> Box<dyn Fn()> {
    let main = Rc::clone(main);
    let palette = palette.as_weak();
    Box::new(move || {
        if let Some(palette) = palette.upgrade() {
            palette::label(&palette);
        }
        main.reword();
        for reword in &others {
            reword();
        }
    })
}
