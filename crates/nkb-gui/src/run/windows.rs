//! The windows the palette opens on request, made and wired together.

use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use nkb_adapters::{PackFolders, SettingsFile};
use slint::{ComponentHandle, PlatformError};

use super::palette::say_in;
use crate::about::About;
use crate::callbacks::on;
use crate::length_limit::{self, LengthLimit};
use crate::live::{self, Command, InUse};
use crate::on_request::{InTheWay, Later, in_the_way_of_a_value};
use crate::pack_folders::{self, FolderLink, Folders};
use crate::packs::{Packs, SystemKeyboard};
use crate::shortcuts::Shortcuts;
use crate::tools::Tools;
use crate::value_window::{HandedOver, ValueWindow};
use crate::{HeaderLinkKind, PacksWindow, Palette, header_links};

/// Every window the palette opens on request.
///
/// The value window is made at start and shown on request: unlike the palette
/// it has no flag to lose when hidden, so hiding it between openings costs
/// nothing. The others are made at their first opening and kept from then on: a
/// window holds a graphics context from the moment it is made (R23, `D167`).
pub(super) struct Windows {
    packs: Rc<Packs>,
    /// The length limit window (`D178`).
    length_limit: Rc<Later<LengthLimit>>,
    /// The pack folders window (`D175`).
    pack_folders: Rc<Later<Folders>>,
    /// The one window the worker's answers about shortcuts are delivered to
    /// (`shortcuts::tell`), from the moment it is made.
    shortcuts: Rc<Later<Shortcuts>>,
    /// The About window (the owner's point 4).
    about: Rc<Later<About>>,
    /// The Tools window (`D207`).
    tools: Rc<Later<Tools>>,
}

impl Windows {
    /// The windows of this run, each opened by the click or the shortcut that
    /// asks for it, and each asking the worker through `asks`.
    pub(super) fn wired(
        palette: &Palette,
        asks: &Sender<Command>,
        in_use: &InUse,
        store: &SettingsFile,
        folders: PackFolders,
    ) -> Result<Self, PlatformError> {
        let link = FolderLink::new(folders);
        let packs = Packs::new(
            PacksWindow::new()?,
            Box::new(SystemKeyboard::default()),
            asks.clone(),
            Arc::clone(in_use),
            say_in(palette),
            link.clone(),
        );
        let windows = Self {
            length_limit: length_limit_window(palette, &packs, asks, in_use, &link),
            pack_folders: pack_folders_window(palette, &packs, asks, link, store),
            packs,
            shortcuts: Shortcuts::later(asks.clone(), say_in(palette)),
            about: About::later(say_in(palette)),
            tools: Tools::later(say_in(palette)),
        };
        windows.open_from(palette, asks);
        windows.stand_aside_for_a_value();
        Ok(windows)
    }

    /// Closes every one of them, with the palette.
    pub(super) fn close(&self) {
        self.packs.close();
        self.shortcuts.close();
        self.about.close();
        self.tools.close();
        self.pack_folders.close();
        self.length_limit.close();
    }

    /// What on the palette opens which window: the name of the pack, the link
    /// under the two switches, and the links in the header (the owner's points
    /// of 2026-10-14) - two pages in the browser, the Tools window and the
    /// About window.
    fn open_from(&self, palette: &Palette, asks: &Sender<Command>) {
        palette.on_open_packs({
            let packs = Rc::clone(&self.packs);
            move || packs.open()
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
            let palette = palette.as_weak();
            move |link| match link {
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

    /// The windows a press that types a value closes first, when they hold the
    /// keyboard, so the value goes to the field the tester was in and never into
    /// a window of ours (`OBS-269`). The length limit and folders windows before
    /// the value window, whose keyboard they take over.
    fn stand_aside_for_a_value(&self) {
        in_the_way_of_a_value(vec![
            Rc::clone(&self.length_limit) as Rc<dyn InTheWay>,
            Rc::clone(&self.pack_folders) as _,
            Rc::clone(&self.packs) as _,
            Rc::clone(&self.about) as _,
            Rc::clone(&self.tools) as _,
        ]);
    }
}

/// The pack folders window, opened by the value window's button and row. Its
/// choices go to the worker, which keeps the settings.
fn pack_folders_window(
    palette: &Palette,
    packs: &Rc<Packs>,
    asks: &Sender<Command>,
    link: FolderLink,
    store: &SettingsFile,
) -> Rc<Later<Folders>> {
    let folders = Folders::later(
        pack_folders::Wiring {
            commands: asks.clone(),
            folders: link.folders,
            value_window: value_window(packs, link.handed_over),
            settings_file: store.path().map(std::path::Path::to_path_buf),
        },
        say_in(palette),
    );
    packs.set_open_folders(Box::new({
        let folders = Rc::clone(&folders);
        move || folders.open()
    }));
    folders
}

/// The length limit window, opened by the first row of the value window. Its
/// values go to the worker, which holds the sequence.
fn length_limit_window(
    palette: &Palette,
    packs: &Rc<Packs>,
    asks: &Sender<Command>,
    in_use: &InUse,
    link: &FolderLink,
) -> Rc<Later<LengthLimit>> {
    let suggested = length_limit::Suggested::default();
    let limit = LengthLimit::later(
        length_limit::Wiring {
            commands: asks.clone(),
            in_use: Arc::clone(in_use),
            suggested: Rc::clone(&suggested),
            value_window: value_window(packs, Rc::clone(&link.handed_over)),
        },
        say_in(palette),
    );
    packs.set_open_limit(Box::new({
        let limit = Rc::clone(&limit);
        move |most| {
            suggested.set(most);
            limit.open();
        }
    }));
    limit
}

/// The value window as a window it opens sees it, handing its keyboard over in
/// `handed_over`.
fn value_window(packs: &Rc<Packs>, handed_over: HandedOver) -> ValueWindow {
    ValueWindow::new(
        handed_over,
        asked_of(packs, Packs::hand_keyboard_over),
        asked_of(packs, Packs::give_way),
    )
}

/// `what` asked of the value window, while there is one. Held weakly: the value
/// window holds what opens the window that asks.
fn asked_of(packs: &Rc<Packs>, what: fn(&Packs)) -> Box<dyn Fn()> {
    Box::new(on(packs, move |packs| what(packs)))
}
