//! The main window as the small one opens it: made and wired together.

use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use nkb_adapters::SettingsFile;
use nkb_adapters::settings_page::{Chosen, Topic};
use slint::{ComponentHandle, Weak};

use super::palette::{self, say_in};
use crate::clipboard::SystemClipboardReader;
use crate::folder_system::SystemFolders;
use crate::keyboard::SystemKeyboard;
use crate::live::{self, Command, InUse, SettingsAtStart, Tell, Told};
use crate::look::Page;
use crate::main_window::{self, Elsewhere, Main, Place};
use crate::on_request::in_the_way_of_a_value;
use crate::window_keys::System;
use crate::{HeaderLinkKind, Palette, header_links, minimized, welcome};

/// How the worker tells the windows its answers: each is handed to the main
/// thread's event loop, where the window it is for takes it.
///
/// The result of the hand-over is dropped for the reason `live::show` gives:
/// after the loop has quit it reports success for work nobody does, and there
/// is no window left to tell.
pub(super) fn tell() -> Tell {
    Box::new(|told| {
        let _ = slint::invoke_from_event_loop(move || match told {
            Told::TeamFolder(news) => main_window::folders::hear(news),
            Told::Main(news) => main_window::hear(news),
            Told::Typed { name, breaks } => welcome::hear(&name, &breaks),
            Told::Settings(news) => main_window::settings::hear(news),
            Told::Shortcuts(news) => main_window::shortcuts::hear(news),
        });
    })
}

/// The main window of this run, opened by the click or the shortcut that asks for
/// it, and asking the worker through `asks`.
pub(super) fn wired(
    palette: &Palette,
    asks: &Sender<Command>,
    in_use: &InUse,
    store: &SettingsFile,
    at_start: &SettingsAtStart,
) -> Rc<Main> {
    let main = Main::new(
        main_window::Wiring {
            keyboard: Box::new(SystemKeyboard::default()),
            commands: asks.clone(),
            in_use: Arc::clone(in_use),
            keys: Box::new(System::default()),
            clipboard: Arc::new(SystemClipboardReader),
            store: store.clone(),
            system: Box::new(SystemFolders),
            reword: reword(palette.as_weak()),
            say: say_in(palette),
            go: Box::new(goes(palette.as_weak())),
        },
        Chosen::of(at_start.kept.settings()),
        at_start.folders.clone(),
    );
    open_from(palette, &main, asks);
    // A press that types a value has it stand aside first, when it holds the
    // keyboard, so the value goes to the field the tester was in and never into a
    // window of ours (`OBS-269`).
    in_the_way_of_a_value(vec![Rc::clone(&main) as _]);
    main
}

/// What on the palette opens which part of the main window: the name of the pack,
/// the link under the two switches, and the links in the header - two pages in
/// the browser, and the tools, the settings and what the program is.
fn open_from(palette: &Palette, main: &Rc<Main>, asks: &Sender<Command>) {
    palette.on_open_packs({
        let main = Rc::clone(main);
        move || main.open()
    });
    live::wire_shortcut_links(
        palette,
        {
            let main = Rc::clone(main);
            move || main.open_at(Place::Setting(Topic::Shortcuts))
        },
        asks,
    );
    palette.on_open_link({
        let main = Rc::clone(main);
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

/// Where the main window's own buttons lead out of it: to a page in the browser,
/// or back to the small window. The answer is what to say when it did not get
/// there.
fn goes(palette: Weak<Palette>) -> impl Fn(Elsewhere) -> Option<String> {
    move |to| {
        match to {
            Elsewhere::GitHub => return header_links::opened(HeaderLinkKind::SourceCode).err(),
            Elsewhere::Donate => return header_links::opened(HeaderLinkKind::Donate).err(),
            Elsewhere::SmallWindow => {
                if let Some(palette) = palette.upgrade() {
                    minimized::bring_back(&palette);
                }
            }
        }
        None
    }
}

/// What says every word of the palette again, once the windows speak another
/// language (`D224`). The main window says its own.
fn reword(palette: Weak<Palette>) -> Box<dyn Fn()> {
    Box::new(move || {
        if let Some(palette) = palette.upgrade() {
            palette::label(&palette);
        }
    })
}
