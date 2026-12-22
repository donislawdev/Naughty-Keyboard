//! What the worker starts from, and the pack it opens first.

use std::cell::{Cell, RefCell};

use nkb_adapters::{
    PackFolders, SettingsFile, SystemClock, default_bindings, i18n, layout_character,
};
use nkb_app::advance_sequence::RouteRequest;
use nkb_app::{AdvanceSequence, KeptSettings, Opening, SettingsMessage};
use nkb_core::hotkeys::Bindings;

use super::command::Tell;
use super::folders::Folders;
use super::memory::Memory;
use super::view::starts_clearing;

/// What the worker starts from.
///
/// The settings were read on the main thread, before the window existed,
/// because whether the palette starts collapsed has to be known before it is
/// drawn. Everything after that - saving included - happens on the worker: a
/// settings folder on a network profile can take seconds to write, and the
/// main thread belongs to Slint.
pub struct Start {
    pub pack: PackAtStart,
    /// How the palette was started - `nkb-gui --clipboard` asks for clipboard
    /// mode (`D71`).
    pub route: RouteRequest,
    pub store: SettingsFile,
    pub settings: SettingsAtStart,
    /// How the shortcuts window hears the answers to its commands. Called on
    /// the WORKER thread, so the main thread hands the answer on through its
    /// event loop - the worker never touches a window.
    pub tell: Tell,
}

/// Which pack the palette opens first.
pub struct PackAtStart {
    /// The pack named on the command line, if any.
    pub asked: Option<String>,
    /// The pack opened when nothing is asked for or remembered.
    pub default_pack: &'static str,
}

/// What the settings gave this run.
pub struct SettingsAtStart {
    pub kept: KeptSettings,
    /// What reading the settings had to say.
    pub said: Vec<SettingsMessage>,
    /// The team's and the tester's own pack folders (`D173`).
    pub folders: PackFolders,
    /// The shortcuts of this run: the defaults with the tester's own on top
    /// (`KeptSettings::bindings`). Read once, on the main thread, because the
    /// hint bar there shows the same ones the worker registers.
    pub bindings: Bindings,
}

impl SettingsAtStart {
    /// Reads the settings and what follows from them, once, on the main thread
    /// before the window exists.
    ///
    /// The shortcuts of this run are read here because the hint bar on that
    /// thread and the registration on the worker must show and take the same
    /// ones. What the tester wrote and could not be used is said with the other
    /// settings - a `Ctrl+Alt` chord (`Option` on a Mac) a keyboard layout types
    /// a character on included (K4d, `D141`): the layouts are read on the main
    /// thread for the worker to answer from.
    #[must_use]
    pub fn read(store: &SettingsFile) -> Self {
        let (settings, mut said) = KeptSettings::open(store);
        let folders = PackFolders::for_run(store, settings.settings(), &said, None);
        let (bindings, refused) = settings.bindings(default_bindings(), &layout_character);
        said.extend(refused);
        Self {
            kept: settings,
            said,
            folders,
            bindings,
        }
    }
}

/// The sequence on its first pack, and what the start had to say.
pub(super) struct Opened<'a> {
    pub(super) sequence: AdvanceSequence,
    /// The pack the messages are about: the one that opened, or the last one
    /// tried.
    pub(super) pack: String,
    pub(super) memory: Memory<'a>,
    /// What reading the settings said, then what opening the pack said.
    pub(super) said: Vec<String>,
}

/// Opens the pack the palette starts on - the one asked for, the one
/// remembered or the default - with the way of meeting the field the settings
/// remember.
pub(super) fn open_first_pack(
    store: &SettingsFile,
    pack: PackAtStart,
    settings: SettingsAtStart,
) -> Opened<'_> {
    let SettingsAtStart {
        mut kept,
        said,
        folders,
        bindings,
    } = settings;
    // Where the settings live, for the sentences that send the tester there.
    let file = store
        .path()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    let mut lines: Vec<String> = said
        .iter()
        .filter_map(|message| i18n::settings_message(message, &file, &bindings))
        .collect();
    let mut sequence = AdvanceSequence::new(Box::new(SystemClock));
    let folders = Folders::new(folders);
    let opened = kept.open_pack(
        store,
        pack.asked.as_deref(),
        pack.default_pack,
        &mut |pack| {
            let (chosen, said) = folders.choose(&mut sequence, pack);
            lines.extend(said);
            chosen
        },
    );
    for note in &opened.notes {
        match note {
            Opening::CouldNotChoose { pack, error } => lines.push(folders.why_not(error, pack)),
            Opening::Settings(message) => {
                lines.extend(i18n::settings_message(message, &file, &bindings));
            }
        }
    }
    // Before the first view, which says how values meet the field (`D101`).
    sequence.set_clearing(starts_clearing(kept.settings()));
    Opened {
        sequence,
        pack: opened.pack,
        memory: Memory {
            kept: RefCell::new(kept),
            store,
            file,
            bindings: Cell::new(bindings),
            folders,
        },
        said: lines,
    }
}
