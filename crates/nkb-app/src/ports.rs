//! Ports: what this layer needs from the outside, stated as traits.
//!
//! Two things are absent on purpose and their absence is the point.
//!
//! There is **no network port**. Not "unused", not "disabled" - absent, so that
//! the promise of never sending anything anywhere is a property of the shape of
//! this program rather than a sentence in a document that nobody can check.
//!
//! There is **no port for reading a target field**. The tool is deliberately
//! blind until the version that introduces the input oracle, and leaving the
//! capability undeclared means it cannot be reached for by accident.
//!
//! One file per subject, and every name is reached as `ports::<name>` whichever
//! file it stands in: a caller asks for what it needs, not for where it is kept.
//! A new port goes to the file of its subject, or to a new one when it has none.

mod clipboard;
mod clock;
mod delivery;
mod keystrokes;
mod pack_format;
mod packs;
mod program_entry;
mod settings;
mod shortcuts;
mod words;

pub use clipboard::{Clipboard, ClipboardError, ClipboardReader, History, PasteError};
pub use clock::Clock;
pub use delivery::{
    Availability, Delivered, DeliveryError, Following, Progress, StopReason, TargetInspector,
    TargetRef, ValueDelivery, Waiting,
};
pub use keystrokes::{KeystrokeError, KeystrokeSender};
pub use pack_format::{Date, PackFormat, TranslationCheck, TranslationTarget};
pub use packs::{
    CatalogueCoverage, CatalogueSource, Found, Listed, PACK_FILE_LIMIT, PackCatalogue, PackOrigin,
    PackSink, PackSource, SinkError, SourceError, SourceSkipped,
};
pub use program_entry::{EntryNews, EntryRefusal, ProgramEntry};
pub use settings::{
    Clearing, POSITIONS_KEPT, RECENT_KEPT, SaveError, SettingChange, Settings, SettingsLoad,
    SettingsNote, SettingsStore, SettingsUnusable, ShortcutUnreadable,
};
pub use shortcuts::{
    DesktopRefusal, GivenShortcut, HotkeyRegistrar, LiveShortcuts, ShortcutRegistration,
    ShortcutsUnavailable, Wait,
};
pub use words::{BoundaryText, ReportText};
