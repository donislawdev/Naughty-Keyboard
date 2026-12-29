//! What the palette remembers between two runs, and the file that holds it.

use nkb_core::hotkeys::{ChordError, HotkeyAction, HotkeyChord};
use nkb_core::identity::ValueKey;
use nkb_core::screens::{Layout, Point};
use nkb_core::support::{Support, UseOfRun};

/// Whether the field is cleared before the value goes in.
///
/// Here rather than beside `send_value::deliver_value`, which takes it, because
/// it is also a setting the palette keeps (`Settings::clearing`, `D101`) - and a
/// port that named a use case's type would point the wrong way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clearing {
    /// Send the value on top of whatever the field holds, at the cursor. No
    /// key other than the value's own characters is pressed.
    Keep,
    /// `Home`, `Shift+End`, `Delete`, then the value. Clears the current line
    /// of the field and never reaches beyond it - so it clears only a focus
    /// confirmed as a text field, and sends the value uncleared elsewhere
    /// (`ClearingOutcome::Skipped`, `D76`).
    Line,
}

/// What the tool remembers between two runs of the palette.
///
/// Every field is an `Option`, and `None` means "the file does not say" - never
/// "false" and never "empty". The caller picks the default, because only the
/// caller knows it: the palette opens `whitespace` and starts expanded, and the
/// next caller may want something else. A default written in here would be a
/// second place that decides it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// The pack the palette last opened on request (`D84`). Only a name with
    /// the shape of a pack identifier ever arrives here.
    pub pack: Option<String>,
    /// Whether the tester last left the palette collapsed (`D83`).
    pub compact: Option<bool>,
    /// Whether the palette clears the line before each typed value or sends it
    /// at the cursor, as the tester last chose (`UX-GUI-005`, `D101`).
    pub clearing: Option<Clearing>,
    /// Whether the palette shows its list of shortcuts or folds it to its
    /// heading, as the tester last left it (`D123`).
    pub shortcut_list: Option<bool>,
    /// The shortcuts the tester wrote (`K4`), in the order the file holds them.
    /// Only chords that READ arrive here - whether each can be used is
    /// [`nkb_core::hotkeys::Bindings::with`]'s question, because the answer
    /// depends on the other nine. Empty means "the file names none", and every
    /// action keeps its default.
    pub shortcuts: Vec<(HotkeyAction, HotkeyChord)>,
    /// Where the tester left the palette, one place per layout of screens
    /// (UX7, `UX-GUI-012`), the most recently changed last. Only a layout that
    /// reads (`Layout::parse`) and a place of two whole numbers arrive here.
    pub positions: Vec<(Layout, Point)>,
    /// Whether the tester has left the start page (`ux-spec.md` 5.1).
    pub welcome_done: Option<bool>,
    /// The values the tester last sent or chose in the main window, the most
    /// recent first, at most [`RECENT_KEPT`] and each once (`UX-GUI-016`).
    /// Only a list whose every entry reads as a value (`ValueKey::parse`)
    /// arrives here - by identifiers, never the value itself.
    pub recent: Vec<ValueKey>,
    /// The folder of packs a team shares (`[packs] team-folder`, `D173`), as
    /// written. Only a full path arrives here: a relative one would mean a
    /// different folder for every place the palette is started from.
    pub team_folder: Option<String>,
    /// The language of the windows the person chose (`[interface] language`,
    /// `D224`), by its code. Only a language this version has arrives here.
    /// `None` is the language of the system.
    pub language: Option<String>,
    /// The colours of the windows (`[interface] theme`, `D228`), by the name of
    /// the theme. Only a theme this version has arrives here.
    pub theme: Option<String>,
    /// The size of the text of the windows, and of everything in them, in
    /// percent (`[interface] text-size` and `window-size`, `D228`). Only a size
    /// the settings page offers arrives here.
    pub text_size: Option<u16>,
    pub window_size: Option<u16>,
    /// Whether the bar at the left edge of the main window shows only its icons
    /// (`[interface] sidebar-collapsed`).
    pub sidebar_collapsed: Option<bool>,
    /// Whether assistants may read the catalogue through `nkb mcp`
    /// (`[assistants] allowed`, `D226`). Anything but `Some(true)` is a no.
    pub assistants: Option<bool>,
    /// How much the program was used, until it asked for support, which it does
    /// once (`[support]`, `D234`). `None` before the first value.
    pub support: Option<Support>,
}

/// One setting the tester changed. A save carries exactly one, so a save can
/// never write back a value it did not mean to touch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingChange {
    Pack(String),
    Compact(bool),
    /// How typed values meet what the field holds (`D101`).
    Clearing(Clearing),
    /// Whether the palette's list of shortcuts stands open (`D123`).
    ShortcutList(bool),
    /// One action's shortcut (K5): `Some` is the chord the tester recorded,
    /// `None` gives the action its default back - by REMOVING the key, so the
    /// action follows the default table of whatever version reads the file
    /// next, rather than pinning today's default (`settings-format.md` 4).
    Shortcut {
        action: HotkeyAction,
        chord: Option<HotkeyChord>,
    },
    /// Every action answers its default shortcut again: the keys of all of them
    /// go in ONE save, so that nothing can stop half way with two actions on one
    /// chord.
    DefaultShortcuts,
    /// Where the palette stands on this layout of screens (UX7). The store
    /// keeps the places of the [`POSITIONS_KEPT`] layouts changed most
    /// recently, so a change may also drop the oldest one
    /// (`settings-format.md` 4).
    Position {
        layout: Layout,
        at: Point,
    },
    /// The tester has left the start page, so the program does not open on it again.
    WelcomeDone,
    /// The values the tester last used, the most recent first - the whole
    /// list, which is one key, so one save writes it whole (`UX-GUI-016`).
    Recent(Vec<ValueKey>),
    /// The team's pack folder (`[packs] team-folder`, `D175`): `Some` is a full
    /// path the page of the folders was given, `None` stops using one - by
    /// REMOVING the key, so a value the file holds and nobody could read goes
    /// with it.
    TeamFolder(Option<String>),
    /// The language of the windows (`D224`): `Some` is the code of one, `None`
    /// follows the system again - by REMOVING the key, for the reason a
    /// restored shortcut removes its own.
    Language(Option<String>),
    /// The colours of the windows, by the name of the theme (`D228`).
    Theme(String),
    /// The size of the text of the windows, in percent (`D228`).
    TextSize(u16),
    /// The size of everything in the windows, in percent (`D228`).
    WindowSize(u16),
    /// The bar at the left edge of the main window with icons alone, or with their
    /// names.
    SidebarCollapsed(bool),
    /// Whether assistants may read the catalogue (`D226`). A no is written
    /// too, so that the file says it rather than leaving it to be guessed.
    Assistants(bool),
    /// The values this run typed, ADDED to what the file says then: another
    /// program may have counted meanwhile (`D234`). Nothing is written once the
    /// program has asked for support.
    Used(UseOfRun),
    /// The program is about to ask for support, and never does again (`D234`). What
    /// was counted for it goes from the file.
    SupportAsked,
}

/// How many values the main window remembers as recent (`UX-GUI-016`, the
/// owner's choice). A list a tester reads at a glance above the pack in use,
/// not a history - the session (`session-format.md`) is the history.
pub const RECENT_KEPT: usize = 8;

/// How many layouts of screens the settings remember a place for.
///
/// Every projector a laptop meets is a layout of its own, and without a limit
/// each would stay in the file for good - which has a size limit of its own
/// (`settings-format.md` 3). Sixteen covers a desk, a dock, home and the
/// meeting rooms of one office.
pub const POSITIONS_KEPT: usize = 16;

/// What reading the settings produced.
///
/// Four answers, not two - document `15` section 5. "No file yet" and "a file
/// nobody can use" both end with the defaults, and they are still different
/// answers: after the first the palette saves as usual, after the second it
/// must not write over what the tester wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsLoad {
    /// Nothing is there yet - the first run, or a file the tester removed.
    /// Nothing is created until something is saved.
    Absent,
    /// Read. What was in the file and not used is in `notes`, and an empty list
    /// means the file was read and everything in it was used.
    Read {
        settings: Settings,
        notes: Vec<SettingsNote>,
    },
    /// A file is there and cannot be used. It stays exactly as it is.
    Unusable(SettingsUnusable),
    /// This machine gives the tool no place for settings: the variable that
    /// names the place is not set, or names no absolute path.
    Nowhere { missing: String },
}

impl SettingsLoad {
    /// Whether these settings say that AI assistants may use the catalogue
    /// (`D226`). Only a file that was read and says yes: no file, no key, a file
    /// that cannot be used and any other value all say that nobody agreed.
    ///
    /// One answer for `nkb`, which asks before every call, and for the Settings
    /// window, which shows it - so the window can never show a no while the
    /// server says yes.
    #[must_use]
    pub fn assistants_allowed(&self) -> bool {
        matches!(self, Self::Read { settings, .. } if settings.assistants == Some(true))
    }
}

/// Something in a readable settings file that was not used - said, not skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsNote {
    /// Keys this version does not know, as dotted paths. They stay in the file
    /// exactly as written: a newer version may have put them there, and a typo
    /// the tester made is theirs to see and fix.
    UnknownKeys { keys: Vec<String> },
    /// A key that must be `true` or `false` holds something else.
    NotTrueOrFalse { key: String },
    /// A key that must name a pack holds something that cannot be one.
    NotAPackName { key: String },
    /// A key that must name a way of clearing - `line` or `none` - holds
    /// something else. The line is cleared, as with no key at all.
    NotAClearing { key: String },
    /// A key that must hold a table of settings holds a single value.
    NotATable { key: String },
    /// A key that must hold a shortcut holds something that does not read as
    /// one. The action keeps its default.
    NotAShortcut {
        key: String,
        why: ShortcutUnreadable,
    },
    /// A remembered place of the palette that does not read: a key that is
    /// not a layout of screens, or a value that is not `x` and `y` as whole
    /// numbers. The palette opens where the system puts it on that layout.
    NotAPosition { key: String },
    /// The list of recent values is not a list of texts that each read as
    /// `pack/value`. None of it is used, and the next save writes it anew.
    NotARecentList { key: String },
    /// A key that must name a folder by its full path holds something else -
    /// not text, empty, or a path relative to wherever the program started.
    /// No team folder is read (`D173`).
    NotAFolderPath { key: String },
    /// A key that must be the code of a language of the program holds
    /// something else, which a newer version may know. The language of the
    /// system is used.
    NotALanguage { key: String },
    /// A key that must name a theme of the program holds something else, which
    /// a newer version may know. The usual theme is used.
    NotATheme { key: String },
    /// A key that must hold one of the sizes the settings page offers holds
    /// something else. The usual size is used.
    NotASize { key: String },
    /// A number or the day in the table that counts the use of the program does
    /// not read. That part of the count starts again (`D234`).
    NotACount { key: String },
}

/// Why a shortcut in the settings file did not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutUnreadable {
    /// Not text at all - a number, `true`, a table.
    NotText,
    /// Text that is not a shortcut, with the part that is wrong.
    Grammar(ChordError),
}

/// Why a settings file that is there cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsUnusable {
    /// The file could not be read - permissions, a device, a folder where the
    /// file should be.
    Unreadable,
    /// Read, but not valid UTF-8.
    NotUtf8,
    /// Larger than any settings file this tool writes, so it was not read: a
    /// path pointing at the wrong file is likelier than a real one this big.
    TooLarge { limit_bytes: u64 },
    /// Not TOML. `line` counts from 1, and `detail` is the parser's own words -
    /// English, and the one thing a tester can quote.
    NotToml { line: usize, detail: String },
    /// No `schema`, or one that is not a whole number.
    SchemaNotDeclared,
    /// Written for a schema this version does not know.
    SchemaTooNew { found: i64 },
}

/// Why a change was not saved. Nothing else was touched either way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// There is no place for settings on this machine.
    Nowhere,
    /// The file on disk cannot be read now, so it was left as it is rather
    /// than replaced by a file holding only what this version understands.
    Unusable(SettingsUnusable),
    /// The place cannot be written to: permissions, a device, a read-only
    /// file, or a file somebody else holds open.
    Unwritable,
}

/// Keeps the settings between two runs of the palette.
///
/// # What the implementation owes the tester
///
/// - Reading creates nothing. A first run leaves no file behind until the
///   tester changes something.
/// - A save changes ONE key and leaves every other byte the tester wrote -
///   comments, keys it does not know, their order - as it was. Document `15`
///   sections 9 and 10.
/// - A file that cannot be understood is never replaced. It is the tester's,
///   and the only copy.
/// - A place that cannot be written to is a state, not a failure
///   (`architektura.md` 6.4): an error comes back, and the caller keeps
///   working without remembering.
pub trait SettingsStore {
    /// Reads the settings. Never fails: every way it can go is an answer.
    fn load(&self) -> SettingsLoad;

    /// Saves one change, and nothing but it.
    ///
    /// # Errors
    ///
    /// [`SaveError`] when there is no place, when the file on disk cannot be
    /// read now, or when the write itself fails.
    fn save(&self, change: &SettingChange) -> Result<(), SaveError> {
        self.save_first(change).map(|_| ())
    }

    /// Saves one change, and says whether the file changed by it: `false` when it
    /// said so already. For a thing that only one of two programs may do, which is
    /// the one that wrote it down first.
    ///
    /// # Errors
    ///
    /// The same as [`Self::save`].
    fn save_first(&self, change: &SettingChange) -> Result<bool, SaveError>;
}
