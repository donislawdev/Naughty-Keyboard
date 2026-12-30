//! The settings file on disk: where it lives, and how it is opened and saved.
//! What its keys mean is in `settings_file/read.rs`, and how one key is changed
//! without touching the rest in `settings_file/change.rs`.
//!
//! The contract - location, keys, what happens to a file this version cannot
//! read - is `docs/settings-format.md`. This module is the one implementation
//! of it, and the notes below are about how, not what.
//!
//! # Where
//!
//! From the environment, never from a system call: `%APPDATA%` on Windows,
//! `$HOME/Library/Application Support` on macOS, `$XDG_CONFIG_HOME` or
//! `$HOME/.config` elsewhere. A variable that is missing, empty or relative
//! names no place, and the answer is `Nowhere` with the variable's name - so
//! the tester learns what to set rather than that "something" failed.
//!
//! ⚠️ The tools that start the palette under test rely on this: they point
//! `APPDATA` at a folder of their own, so a measurement never reads the
//! owner's settings and never writes into them. A change to how the place is
//! found is a change to those tools too.
//!
//! # Atomic, and in the right place
//!
//! The text is written by `atomic_write`, the writer `PackSink::replace` uses
//! too: a neighbouring temporary name that carries the process number and a
//! serial, a flush and a rename, so an interrupted save leaves the old file or
//! the new one and never half of one. A read-only file is refused on every
//! system, and a settings file that is a symbolic link is written THROUGH the
//! link, so a tester's dotfiles folder is not quietly cut out of the loop. On
//! Linux and macOS a new settings file is readable by its owner only, and an
//! existing one keeps its permission bits.
//!
//! # One save at a time (R07)
//!
//! Two palettes can run at once (the second gets no shortcuts, `D144`, and
//! still saves), and both save when they close: the place of the palette and
//! the list of recent values. Each save reads the file again, but between that
//! read and its rename another save could land and be written over, and what
//! it lost was a whole session's recent values, not one key a tester sets
//! again with one press. So a save holds `settings.lock`, beside the file, from
//! the read to the rename. It waits a second at most, then saves as before.

mod change;
mod read;
mod support;
#[cfg(test)]
mod test_kit;

use std::ffi::OsString;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nkb_app::{SaveError, SettingChange, SettingsLoad, SettingsStore, SettingsUnusable};
use toml_edit::{DocumentMut, Item, Value};

use crate::atomic_write::{write_atomically, write_target};
use change::set;
use read::settings_of;

/// The one schema this version reads and writes.
pub const SCHEMA: i64 = 1;

/// The largest settings file this version reads, in bytes.
///
/// The files this tool writes are well under one kilobyte. A limit sixty-four
/// times that leaves room for years of new keys, and still refuses a path
/// that points at the wrong file before reading all of it into memory.
pub const LIMIT_BYTES: u64 = 64 * 1024;

const FILE_NAME: &str = "settings.toml";
const FOLDER: &str = "Naughty Keyboard";
/// The folder under `$XDG_CONFIG_HOME` - lower case and without a space, the
/// convention of that folder.
const FOLDER_XDG: &str = "naughty-keyboard";

/// The three conventions for where a user's settings live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum System {
    Windows,
    MacOs,
    OtherUnix,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    File(PathBuf),
    Nowhere { missing: &'static str },
}

/// The settings file of one user, or the absence of a place for it.
#[derive(Debug, Clone)]
pub struct SettingsFile {
    place: Place,
}

impl SettingsFile {
    /// The settings file of the user running this process.
    #[must_use]
    pub fn for_this_user() -> Self {
        let system = if cfg!(windows) {
            System::Windows
        } else if cfg!(target_os = "macos") {
            System::MacOs
        } else {
            System::OtherUnix
        };
        Self {
            place: locate(system, &|name| std::env::var_os(name)),
        }
    }

    /// A settings file at exactly this path.
    #[must_use]
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self {
            place: Place::File(path.into()),
        }
    }

    /// Where the file is, for a sentence that tells the tester where to look.
    /// `None` when there is no place.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        match &self.place {
            Place::File(path) => Some(path),
            Place::Nowhere { .. } => None,
        }
    }

    /// The tester's own folder of packs (`pack-format.md` 12, `D173`): `packs`
    /// beside this file. Named here, where the file is placed, so the two can
    /// never be looked for in two different ways - and so the instruments that
    /// give the palette its own `APPDATA` give it its own empty pack folder
    /// with it. `None` when there is no place for the file.
    ///
    /// Reading never creates it, as reading never creates the settings file.
    #[must_use]
    pub fn own_packs_folder(&self) -> Option<PathBuf> {
        self.path()
            .and_then(Path::parent)
            .map(|folder| folder.join(OWN_PACKS))
    }
}

/// The name of the own pack folder beside the settings file.
const OWN_PACKS: &str = "packs";

/// Where the settings live on `system`, read from the environment by `var`.
///
/// Only an absolute path counts: XDG says a relative `XDG_CONFIG_HOME` is to be
/// ignored, and a relative `APPDATA` or `HOME` would put the file wherever the
/// palette happened to be started from.
fn locate(system: System, var: &dyn Fn(&str) -> Option<OsString>) -> Place {
    let absolute = |name: &str| {
        var(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    let (folder, missing) = match system {
        System::Windows => (absolute("APPDATA").map(|base| base.join(FOLDER)), "APPDATA"),
        System::MacOs => (
            absolute("HOME").map(|home| {
                home.join("Library")
                    .join("Application Support")
                    .join(FOLDER)
            }),
            "HOME",
        ),
        System::OtherUnix => (
            absolute("XDG_CONFIG_HOME")
                .or_else(|| absolute("HOME").map(|home| home.join(".config")))
                .map(|base| base.join(FOLDER_XDG)),
            "HOME",
        ),
    };
    folder.map_or(Place::Nowhere { missing }, |folder| {
        Place::File(folder.join(FILE_NAME))
    })
}

/// Why reading the file did not produce text.
enum ReadFailure {
    /// Nothing there.
    Missing,
    /// Something there that cannot be used.
    Unusable(SettingsUnusable),
}

/// The file's text, read with the size limit.
fn read_text(path: &Path) -> Result<String, ReadFailure> {
    let file = std::fs::File::open(path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => ReadFailure::Missing,
        _ => ReadFailure::Unusable(SettingsUnusable::Unreadable),
    })?;
    // One byte past the limit, so "exactly at the limit" and "over it" are told
    // apart without trusting a length the file system reports - a special file
    // reports none.
    let mut bytes = Vec::new();
    file.take(LIMIT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ReadFailure::Unusable(SettingsUnusable::Unreadable))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > LIMIT_BYTES {
        return Err(ReadFailure::Unusable(SettingsUnusable::TooLarge {
            limit_bytes: LIMIT_BYTES,
        }));
    }
    String::from_utf8(bytes).map_err(|_| ReadFailure::Unusable(SettingsUnusable::NotUtf8))
}

/// The document, when this version can use it at all.
fn understand(text: &str) -> Result<DocumentMut, SettingsUnusable> {
    let document: DocumentMut = text.parse().map_err(|error: toml_edit::TomlError| {
        // Counted over bytes rather than by slicing the text, so an offset
        // that does not fall on a character boundary cannot panic.
        let line = error.span().map_or(1, |span| {
            let end = span.start.min(text.len());
            text.as_bytes()[..end]
                .iter()
                .filter(|byte| **byte == b'\n')
                .count()
                + 1
        });
        SettingsUnusable::NotToml {
            line,
            detail: error.message().to_owned(),
        }
    })?;
    match document.get("schema").and_then(Item::as_integer) {
        Some(SCHEMA) => Ok(document),
        Some(found) if found > SCHEMA => Err(SettingsUnusable::SchemaTooNew { found }),
        _ => Err(SettingsUnusable::SchemaNotDeclared),
    }
}

/// Whether every line of `text` ends with CRLF.
fn uses_crlf(text: &str) -> bool {
    text.contains("\r\n") && !text.replace("\r\n", "").contains('\n')
}

/// The lock file beside the settings file that gives one save at a time the
/// file, from reading it to renaming the new text over it (R07).
const SAVE_LOCK: &str = "settings.lock";

/// How long a save waits for a save of another process. A save takes
/// milliseconds, so a lock held longer belongs to a process that is stuck.
const SAVE_WAIT: Duration = Duration::from_secs(1);

/// The save lock beside `path`, held when this returns `Some`, and released
/// when the file is dropped or the process ends, however it ends.
///
/// `None` after `wait`, or when the lock cannot be asked about at all: the save
/// then goes ahead unlocked, as every save did before the lock existed. A
/// stuck palette must not cost another one its settings.
fn take_turn(path: &Path, wait: Duration) -> Option<File> {
    let folder = path.parent()?;
    std::fs::create_dir_all(folder).ok()?;
    // Not truncated: the file has no content, and a second process opening it
    // must not touch what the first holds.
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join(SAVE_LOCK))
        .ok()?;
    let deadline = Instant::now() + wait;
    loop {
        match file.try_lock() {
            Ok(()) => return Some(file),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => return None,
        }
    }
}

impl SettingsStore for SettingsFile {
    fn load(&self) -> SettingsLoad {
        let path = match &self.place {
            Place::File(path) => path,
            Place::Nowhere { missing } => {
                return SettingsLoad::Nowhere {
                    missing: (*missing).to_owned(),
                };
            }
        };
        let text = match read_text(path) {
            Ok(text) => text,
            Err(ReadFailure::Missing) => return SettingsLoad::Absent,
            Err(ReadFailure::Unusable(why)) => return SettingsLoad::Unusable(why),
        };
        match understand(&text) {
            Ok(document) => {
                let (settings, notes) = settings_of(&document);
                SettingsLoad::Read { settings, notes }
            }
            Err(why) => SettingsLoad::Unusable(why),
        }
    }

    fn save_first(&self, change: &SettingChange) -> Result<bool, SaveError> {
        self.save_within(change, SAVE_WAIT)
    }
}

impl SettingsFile {
    /// One save, waiting at most `wait` for the turn of another process. Whether
    /// the file changed by it.
    fn save_within(&self, change: &SettingChange, wait: Duration) -> Result<bool, SaveError> {
        let path = match &self.place {
            Place::File(path) => path,
            Place::Nowhere { .. } => return Err(SaveError::Nowhere),
        };
        // Beside the path the palettes were given, not beside the file a link
        // points to: two processes agree on the first.
        let _turn = take_turn(path, wait);
        let target = write_target(path).map_err(|_| SaveError::Unwritable)?;
        let (mut document, crlf) = match read_text(&target) {
            Ok(text) => (
                understand(&text).map_err(SaveError::Unusable)?,
                uses_crlf(&text),
            ),
            Err(ReadFailure::Missing) => {
                let mut document = DocumentMut::new();
                document.insert("schema", Item::Value(Value::from(SCHEMA)));
                (document, false)
            }
            Err(ReadFailure::Unusable(why)) => return Err(SaveError::Unusable(why)),
        };
        if !set(&mut document, change) {
            return Ok(false);
        }
        let mut text = document.to_string();
        if crlf {
            text = text.replace("\r\n", "\n").replace('\n', "\r\n");
        }
        // The folder is made by the first save. A read-only file is refused by
        // the writer, after `set`, so a change already in the file still
        // answers without a write.
        let folder = target.parent().ok_or(SaveError::Unwritable)?;
        std::fs::create_dir_all(folder).map_err(|_| SaveError::Unwritable)?;
        write_atomically(&target, &text).map_err(|_| SaveError::Unwritable)?;
        Ok(true)
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::settings_file::test_kit::{Scratch, read};
    use nkb_app::Settings;

    fn unusable(store: &SettingsFile) -> SettingsUnusable {
        match store.load() {
            SettingsLoad::Unusable(why) => why,
            other => panic!("expected an unusable file, got {other:?}"),
        }
    }

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        }
    }

    #[test]
    fn each_system_puts_the_file_where_its_own_convention_says() {
        // An absolute path on whatever machine runs the test, because what
        // counts as absolute is the host's question.
        let base = std::env::temp_dir();
        let base_text = base.to_string_lossy().into_owned();

        assert_eq!(
            locate(System::Windows, &env(&[("APPDATA", &base_text)])),
            Place::File(base.join("Naughty Keyboard").join("settings.toml"))
        );
        assert_eq!(
            locate(System::MacOs, &env(&[("HOME", &base_text)])),
            Place::File(
                base.join("Library")
                    .join("Application Support")
                    .join("Naughty Keyboard")
                    .join("settings.toml")
            )
        );
        assert_eq!(
            locate(System::OtherUnix, &env(&[("HOME", &base_text)])),
            Place::File(
                base.join(".config")
                    .join("naughty-keyboard")
                    .join("settings.toml")
            )
        );
        let xdg = base.join("xdg");
        let xdg_text = xdg.to_string_lossy().into_owned();
        assert_eq!(
            locate(
                System::OtherUnix,
                &env(&[("HOME", &base_text), ("XDG_CONFIG_HOME", &xdg_text)])
            ),
            Place::File(xdg.join("naughty-keyboard").join("settings.toml")),
            "XDG_CONFIG_HOME wins over HOME"
        );
    }

    #[test]
    fn a_missing_empty_or_relative_variable_names_no_place_and_says_which() {
        assert_eq!(
            locate(System::Windows, &env(&[])),
            Place::Nowhere { missing: "APPDATA" }
        );
        assert_eq!(
            locate(System::Windows, &env(&[("APPDATA", "")])),
            Place::Nowhere { missing: "APPDATA" }
        );
        assert_eq!(
            locate(System::Windows, &env(&[("APPDATA", "relative")])),
            Place::Nowhere { missing: "APPDATA" }
        );
        assert_eq!(
            locate(System::MacOs, &env(&[])),
            Place::Nowhere { missing: "HOME" }
        );
        // XDG says a relative XDG_CONFIG_HOME is to be ignored - not obeyed,
        // and not a reason to give up while HOME is there.
        let base = std::env::temp_dir();
        let base_text = base.to_string_lossy().into_owned();
        assert_eq!(
            locate(
                System::OtherUnix,
                &env(&[("XDG_CONFIG_HOME", "relative"), ("HOME", &base_text)])
            ),
            Place::File(
                base.join(".config")
                    .join("naughty-keyboard")
                    .join("settings.toml")
            )
        );
        assert_eq!(
            locate(System::OtherUnix, &env(&[("XDG_CONFIG_HOME", "relative")])),
            Place::Nowhere { missing: "HOME" }
        );
    }

    #[test]
    fn no_place_answers_both_questions_without_touching_anything() {
        let store = SettingsFile {
            place: Place::Nowhere { missing: "APPDATA" },
        };
        assert_eq!(
            store.load(),
            SettingsLoad::Nowhere {
                missing: String::from("APPDATA")
            }
        );
        assert_eq!(
            store.save(&SettingChange::Compact(true)),
            Err(SaveError::Nowhere)
        );
        assert_eq!(store.path(), None);
    }

    #[test]
    fn a_first_run_finds_nothing_and_creates_nothing() {
        let scratch = Scratch::new("first-run");
        assert_eq!(scratch.store().load(), SettingsLoad::Absent);
        assert!(
            !scratch.0.exists(),
            "reading created the folder - a first run must leave nothing behind"
        );
    }

    #[test]
    fn the_own_pack_folder_is_beside_the_settings_file_and_absent_with_it() {
        let file = SettingsFile::at(PathBuf::from("base").join(FILE_NAME));
        assert_eq!(
            file.own_packs_folder(),
            Some(PathBuf::from("base").join("packs"))
        );
        let nowhere = SettingsFile {
            place: Place::Nowhere { missing: "HOME" },
        };
        assert_eq!(nowhere.own_packs_folder(), None);
    }

    #[test]
    fn a_byte_order_mark_is_read_past() {
        let scratch = Scratch::new("bom");
        scratch.write("\u{FEFF}schema = 1\n[palette]\ncompact = true\n");
        assert_eq!(read(&scratch.store()).0.compact, Some(true));
    }

    /// Every way a file can be unusable, each checked for the answer AND for
    /// the file being byte for byte what it was after a save was tried.
    #[test]
    fn a_file_that_cannot_be_used_is_named_and_never_written_over() {
        let over_the_limit = {
            let mut text = String::from("schema = 1\n# ");
            text.push_str(&"x".repeat(usize::try_from(LIMIT_BYTES).unwrap_or(0)));
            text.into_bytes()
        };
        let cases: Vec<(&str, Vec<u8>, SettingsUnusable)> = vec![
            (
                "syntax",
                b"schema = 1\n[palette\ncompact = true\n".to_vec(),
                SettingsUnusable::NotToml {
                    line: 2,
                    detail: String::from("unclosed table, expected `]`"),
                },
            ),
            (
                "not-utf8",
                b"schema = 1\n# \xFF\n".to_vec(),
                SettingsUnusable::NotUtf8,
            ),
            (
                "no-schema",
                b"[palette]\ncompact = true\n".to_vec(),
                SettingsUnusable::SchemaNotDeclared,
            ),
            (
                "schema-text",
                b"schema = \"1\"\n".to_vec(),
                SettingsUnusable::SchemaNotDeclared,
            ),
            (
                "schema-zero",
                b"schema = 0\n".to_vec(),
                SettingsUnusable::SchemaNotDeclared,
            ),
            (
                "schema-newer",
                b"schema = 2\n[palette]\ncompact = true\n".to_vec(),
                SettingsUnusable::SchemaTooNew { found: 2 },
            ),
            (
                "too-large",
                over_the_limit,
                SettingsUnusable::TooLarge {
                    limit_bytes: LIMIT_BYTES,
                },
            ),
        ];
        for (name, bytes, expected) in cases {
            let scratch = Scratch::new(&format!("unusable-{name}"));
            scratch.write_bytes(&bytes);
            assert_eq!(unusable(&scratch.store()), expected, "{name}");
            assert_eq!(
                scratch.store().save(&SettingChange::Compact(false)),
                Err(SaveError::Unusable(expected)),
                "{name}"
            );
            assert_eq!(scratch.bytes(), bytes, "{name}: the file was written over");
            assert!(
                scratch.leftovers().is_empty(),
                "{name}: {:?}",
                scratch.leftovers()
            );
        }
    }

    #[test]
    fn a_file_exactly_at_the_limit_is_still_read() {
        let scratch = Scratch::new("at-limit");
        let mut text = String::from("schema = 1\n# ");
        let room = usize::try_from(LIMIT_BYTES).unwrap_or(0) - text.len();
        text.push_str(&"x".repeat(room));
        assert_eq!(u64::try_from(text.len()).ok(), Some(LIMIT_BYTES));
        scratch.write(&text);
        assert_eq!(read(&scratch.store()).0, Settings::default());
    }

    #[test]
    fn a_folder_where_the_file_should_be_is_unreadable_and_stays_a_folder() {
        let scratch = Scratch::new("folder");
        std::fs::create_dir_all(scratch.file()).expect("a folder in the file's place");
        assert_eq!(unusable(&scratch.store()), SettingsUnusable::Unreadable);
        assert_eq!(
            scratch.store().save(&SettingChange::Compact(true)),
            Err(SaveError::Unusable(SettingsUnusable::Unreadable))
        );
        assert!(scratch.file().is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn a_settings_file_that_is_a_link_is_written_through_the_link() {
        let scratch = Scratch::new("link");
        let real = scratch.0.join("dotfiles").join("settings.toml");
        std::fs::create_dir_all(real.parent().expect("a parent")).expect("dotfiles");
        std::fs::write(&real, "schema = 1\n").expect("the real file");
        std::fs::create_dir_all(scratch.0.join("nested")).expect("nested");
        std::os::unix::fs::symlink(&real, scratch.file()).expect("a link");

        assert_eq!(scratch.store().save(&SettingChange::Compact(true)), Ok(()));
        assert!(
            std::fs::symlink_metadata(scratch.file())
                .expect("still there")
                .file_type()
                .is_symlink(),
            "the link was replaced by a plain file"
        );
        assert!(
            std::fs::read_to_string(&real)
                .expect("the real file")
                .contains("compact = true")
        );
    }

    #[test]
    fn a_save_waits_while_another_process_holds_the_turn() {
        // R07. The holder is a second handle on the lock file, which the system
        // treats as it treats another process.
        let scratch = Scratch::new("turn");
        scratch.write("schema = 1\n");
        let holder = take_turn(&scratch.file(), Duration::ZERO).expect("a free lock");
        let store = scratch.store();
        let saving = std::thread::spawn(move || {
            store.save_within(&SettingChange::Compact(true), Duration::from_secs(30))
        });

        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(
            scratch.text(),
            "schema = 1\n",
            "the save did not wait for its turn"
        );
        drop(holder);

        assert_eq!(saving.join().expect("the saving thread"), Ok(true));
        assert!(
            scratch.text().contains("compact = true"),
            "{}",
            scratch.text()
        );
    }

    #[test]
    fn a_save_waits_its_whole_turn_and_then_goes_ahead() {
        // Never worse than before the lock: a process stuck holding it does not
        // cost another one its settings. The wait is measured on the clock of the
        // save itself. A look at the file after a pause cannot tell a save that
        // waits from one a busy machine has not started yet.
        let scratch = Scratch::new("stuck-turn");
        scratch.write("schema = 1\n");
        let _holder = take_turn(&scratch.file(), Duration::ZERO).expect("a free lock");
        let wait = Duration::from_secs(1);

        let started = Instant::now();
        assert_eq!(
            scratch
                .store()
                .save_within(&SettingChange::Compact(true), wait),
            Ok(true)
        );
        let waited = started.elapsed();

        assert!(waited >= wait, "the save went ahead after {waited:?}");
        assert!(
            scratch.text().contains("compact = true"),
            "{}",
            scratch.text()
        );
        assert!(scratch.leftovers().is_empty(), "{:?}", scratch.leftovers());
    }

    #[cfg(unix)]
    #[test]
    fn a_new_settings_file_is_readable_by_its_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new("private");

        assert_eq!(scratch.store().save(&SettingChange::Compact(true)), Ok(()));

        let bits = std::fs::metadata(scratch.file())
            .expect("the file is there")
            .permissions()
            .mode();
        assert_eq!(bits & 0o777, 0o600, "{bits:o}");
    }
}
