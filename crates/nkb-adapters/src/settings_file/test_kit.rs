//! What the tests of the settings file share: a folder of its own for each
//! test, and the two readings of a file.
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]

use std::path::PathBuf;

use nkb_app::{Settings, SettingsLoad, SettingsNote, SettingsStore};
use nkb_core::identity::ValueKey;
use nkb_core::screens::Layout;

use super::{FILE_NAME, SAVE_LOCK, SettingsFile};

/// A folder of its own for one test, removed when the test ends.
///
/// Real files rather than a double, because what is being trusted is the
/// operating system: rename, read-only files, a folder that is not there.
pub(super) struct Scratch(pub(super) PathBuf);

impl Scratch {
    pub(super) fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("nkb-settings-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        Self(path)
    }
    pub(super) fn file(&self) -> PathBuf {
        self.0.join("nested").join(FILE_NAME)
    }
    pub(super) fn store(&self) -> SettingsFile {
        SettingsFile::at(self.file())
    }
    pub(super) fn write(&self, text: &str) {
        self.write_bytes(text.as_bytes());
    }
    pub(super) fn write_bytes(&self, bytes: &[u8]) {
        std::fs::create_dir_all(self.0.join("nested")).expect("a scratch folder");
        std::fs::write(self.file(), bytes).expect("a scratch file");
    }
    pub(super) fn text(&self) -> String {
        std::fs::read_to_string(self.file()).expect("the file is there")
    }
    pub(super) fn bytes(&self) -> Vec<u8> {
        std::fs::read(self.file()).expect("the file is there")
    }
    pub(super) fn leftovers(&self) -> Vec<String> {
        std::fs::read_dir(self.0.join("nested"))
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .filter(|name| name != FILE_NAME && name != SAVE_LOCK)
                    .collect()
            })
            .unwrap_or_default()
    }
}

impl Drop for Scratch {
    #[allow(
        clippy::permissions_set_readonly_false,
        reason = "a scratch file made read-only by a test has to go"
    )]
    fn drop(&mut self) {
        if let Ok(meta) = std::fs::metadata(self.file()) {
            let mut permissions = meta.permissions();
            permissions.set_readonly(false);
            let _ = std::fs::set_permissions(self.file(), permissions);
        }
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) fn read(store: &SettingsFile) -> (Settings, Vec<SettingsNote>) {
    match store.load() {
        SettingsLoad::Read { settings, notes } => (settings, notes),
        other => panic!("expected a readable file, got {other:?}"),
    }
}

/// A full path on the system the test runs on, written as a TOML literal
/// string so a Windows backslash needs no escape.
pub(super) fn full_path() -> String {
    if cfg!(windows) {
        String::from("C:\\work\\qa packs")
    } else {
        String::from("/work/qa packs")
    }
}

pub(super) fn layout(text: &str) -> Layout {
    Layout::parse(text).expect("a layout")
}

pub(super) fn key(pack: &str, value: &str) -> ValueKey {
    ValueKey {
        pack: pack.to_owned(),
        value: value.to_owned(),
    }
}
