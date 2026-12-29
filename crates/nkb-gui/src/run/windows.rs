//! The windows the palette opens on request, made and wired together.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use nkb_adapters::SettingsFile;
use nkb_adapters::settings_page::{Chosen, Topic};
use slint::{ComponentHandle, Weak};

use super::palette::{self, say_in};
use crate::clipboard::SystemClipboardReader;
use crate::keyboard::SystemKeyboard;
use crate::live::{self, Command, InUse, SettingsAtStart, Tell, Told};
use crate::look::Page;
use crate::main_window::{self, Elsewhere, Main, Place};
use crate::on_request::{InTheWay, Later, in_the_way_of_a_value};
use crate::pack_folders::{self, Folders, SharedFolders, SystemFolders};
use crate::window_keys::System;
use crate::{HeaderLinkKind, Palette, header_links, minimized, welcome};

/// Every window the palette opens on request.
///
/// The main window is made at every opening and gone once it closes. The others
/// are made at their first opening and kept from then on: a window holds what it
/// is drawn with from the moment it is made (R23, `D167`).
pub(super) struct Windows {
    main: Rc<Main>,
    /// The pack folders window (`D175`).
    pack_folders: Rc<Later<Folders>>,
}

/// How the worker tells the windows its answers: each is handed to the main
/// thread's event loop, where the window it is for takes it.
///
/// The result of the hand-over is dropped for the reason `live::show` gives:
/// after the loop has quit it reports success for work nobody does, and there
/// is no window left to tell.
pub(super) fn tell() -> Tell {
    Box::new(|told| {
        let _ = slint::invoke_from_event_loop(move || match told {
            Told::TeamFolder(news) => {
                pack_folders::hear(news);
                main_window::folders_changed();
            }
            Told::Main(news) => main_window::hear(news),
            Told::Typed { name, breaks } => welcome::hear(&name, &breaks),
            Told::Settings(news) => main_window::settings::hear(news),
            Told::Shortcuts(news) => main_window::shortcuts::hear(news),
        });
    })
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
        let main = Main::new(
            main_window::Wiring {
                keyboard: Box::new(SystemKeyboard::default()),
                commands: asks.clone(),
                in_use: Arc::clone(in_use),
                folders,
                keys: Box::new(System::default()),
                clipboard: Arc::new(SystemClipboardReader),
                store: store.clone(),
                system: Box::new(SystemFolders),
                reword: reword_all(palette, vec![rewords(&pack_folders)]),
                say: say_in(palette),
                go: Box::new(goes(palette.as_weak(), opens(&pack_folders))),
            },
            Chosen::of(at_start.kept.settings()),
        );
        let windows = Self { main, pack_folders };
        windows.open_from(palette, asks);
        windows.stand_aside_for_a_value();
        windows
    }

    /// Closes every one of them, with the palette.
    pub(super) fn close(&self) {
        self.main.close();
        self.pack_folders.close();
    }

    /// What on the palette opens which window: the name of the pack, the link
    /// under the two switches, and the links in the header - two pages in the
    /// browser, and the tools, the settings and what the program is in the main
    /// window.
    fn open_from(&self, palette: &Palette, asks: &Sender<Command>) {
        palette.on_open_packs({
            let main = Rc::clone(&self.main);
            move || main.open()
        });
        live::wire_shortcut_links(
            palette,
            {
                let main = Rc::clone(&self.main);
                move || main.open_at(Place::Setting(Topic::Shortcuts))
            },
            asks,
        );
        palette.on_open_link({
            let main = Rc::clone(&self.main);
            let palette = palette.as_weak();
            move |link| match link {
                HeaderLinkKind::Settings => main.open_at(Place::Setting(Topic::Appearance)),
                HeaderLinkKind::About => main.open_at(Place::Setting(Topic::About)),
                HeaderLinkKind::Tools => main.open_at(Place::Page(Page::Tools)),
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
            Rc::clone(&self.main) as _,
        ]);
    }
}

/// Where the main window's own buttons lead out of it: to the folders of the
/// packs, to a page in the browser, or back to the small window. The answer is
/// what to say when it did not get there.
fn goes(palette: Weak<Palette>, folders: Box<dyn Fn()>) -> impl Fn(Elsewhere) -> Option<String> {
    move |to| {
        match to {
            Elsewhere::GitHub => return header_links::opened(HeaderLinkKind::SourceCode).err(),
            Elsewhere::Donate => return header_links::opened(HeaderLinkKind::Donate).err(),
            Elsewhere::SmallWindow => {
                if let Some(palette) = palette.upgrade() {
                    minimized::bring_back(&palette);
                }
            }
            Elsewhere::Folders => folders(),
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

/// What says every word of the palette and of `others` again, once the windows
/// speak another language. The main window says its own.
fn reword_all(palette: &Palette, others: Vec<Box<dyn Fn()>>) -> Box<dyn Fn()> {
    let palette = palette.as_weak();
    Box::new(move || {
        if let Some(palette) = palette.upgrade() {
            palette::label(&palette);
        }
        for reword in &others {
            reword();
        }
    })
}
