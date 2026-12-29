//! Adapters: everything that knows about a file format or a disk.
//!
//! Each adapter knows everything on its own side and nothing on the other.
//! They implement the ports declared by `nkb-app`, which is why the dependency
//! points this way and not the other.

#![forbid(unsafe_code)]

pub mod about;
pub mod appearance;
pub(crate) mod atomic_write;
pub mod boundary_text;
pub mod built_in;
pub mod canonical;
pub mod catalogue;
pub mod character_cells;
pub mod clipboard_delivery;
pub mod coded;
pub mod english;
pub mod focus;
pub mod folders_page;
pub mod fs;
pub mod help_page;
pub mod i18n;
pub mod json;
pub mod keyboard;
pub mod language;
pub mod pack_folder;
pub mod page;
pub mod portal_entry;
// The list of the extension's panel - the packs, the query and the selected
// row - and the search every window shares. No toolkit in it, so it is tested
// without a panel (GUI rule 15, `D209`).
pub mod picker;
// The form of a generator: the rule a field states, typed a key press at a
// time, and the values it gives (`D178`, `D217`). No toolkit in it either, so
// the main window and the extension's panel walk the same form (`D209`).
pub mod generator_form;
pub mod generators_page;
pub mod lint_text;
pub mod portal_shortcuts;
pub mod query;
pub(crate) mod read_pack;
pub mod report_text;
pub mod screens;
pub mod settings_file;
pub mod settings_page;
pub(crate) mod shortcut_claim;
pub mod shortcuts;
pub mod shortcuts_page;
pub mod side_list;
pub mod skeleton;
pub mod startup;
pub mod system_folders;
pub mod team_folder;
pub mod theme;
pub mod thing_list;
pub mod toml_pack;
pub mod tool_text;
pub mod tool_view;
pub mod tools_page;
// What the shipped typeface draws by itself (`D52`, `D66`). Here rather than in
// the core because it is a fact about a file the palette and the extension
// carry, and the core must not learn where its tables come from.
pub mod typeface;
pub mod values_page;
pub mod web_page;

pub use boundary_text::BoundaryWords;
pub use built_in::BUILT_IN_PACKS;
pub use catalogue::{BuiltInCatalogue, FolderCatalogue, FolderCopy, FolderHolds, PackFolders};
pub use clipboard_delivery::ClipboardDelivery;
pub use focus::{
    Aside, KeptFocus, LentFocus, StackingError, await_the_field, holds_keyboard, is_in_front,
    no_keyboard_menu, stand_over_full_screen, step_aside, step_back,
};
pub use fs::{
    DirectoryPackSink, DirectoryPackSource, NotAPackFile, SystemClock, read_at_most,
    read_file_at_most,
};
pub use keyboard::DirectInjection;
pub use pack_folder::{FOLDER_WAIT, PackFolder};
pub use portal_entry::PortalEntry;
pub use portal_shortcuts::PortalShortcuts;
pub use report_text::EnglishReport;
pub use settings_file::SettingsFile;
pub use shortcuts::{
    ChordHeld, GlobalShortcuts, chord_held, default_bindings, layout_character, refresh_layouts,
};
pub use startup::{report_window_failure, report_worker_failure};
pub use team_folder::{TeamFolderRefusal, take_team_folder};
pub use toml_pack::TomlPackFormat;

/// Asks the system to take back the memory the program is done with. Passed on as
/// it is: a window layer calls it when its large window has gone, and what the
/// system does with it is `nkb-sys`'s to know.
pub use nkb_sys::memory::give_back_unused;
pub use nkb_sys::window::FocusError;
