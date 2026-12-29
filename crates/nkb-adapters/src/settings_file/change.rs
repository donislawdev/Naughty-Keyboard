//! How one key of the settings file is changed.
//!
//! # One key, and every other byte left alone
//!
//! A save reads the file AGAIN, changes one key with `toml_edit` and writes the
//! document back. Reading again rather than writing from memory is what keeps
//! an edit the tester made while the palette ran. `toml_edit` keeps comments,
//! blank lines, order and keys this version does not know. Three things it
//! does not keep were measured with a probe on 0.25.13 and are put back here:
//!
//! - a comment after a replaced value goes with the value, so the value's
//!   decoration is carried over.
//! - line endings come out as LF, so a file written with CRLF throughout gets
//!   CRLF back.
//! - an index into a missing table makes an inline table, so a missing
//!   `[palette]` is inserted as a table of its own.

use nkb_app::{POSITIONS_KEPT, SettingChange};
use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};
use nkb_core::identity::ValueKey;
use nkb_core::screens::Point;
use toml_edit::{Array, DocumentMut, Item, Table, TableLike, Value};

use super::read::{clearing_named, clearing_word, position_of, recent_of};
use super::support::{add_run, set_asked};

/// Puts one change into the document. `false` when it was already there, so
/// the file does not need writing at all.
pub(super) fn set(document: &mut DocumentMut, change: &SettingChange) -> bool {
    match change {
        SettingChange::Position { layout, at } => set_position(document, &layout.text(), *at),
        // Only the keys of actions this version knows: a shortcut a newer one
        // wrote is not this one's to remove.
        SettingChange::DefaultShortcuts => {
            HotkeyAction::ALL
                .into_iter()
                .fold(false, |changed, action| {
                    let gone = SettingChange::Shortcut {
                        action,
                        chord: None,
                    };
                    set_key(document, &gone) || changed
                })
        }
        SettingChange::Used(run) => add_run(document, *run),
        SettingChange::SupportAsked => set_asked(document),
        _ => set_key(document, change),
    }
}

/// Puts one remembered place into `[palette.position]` as the most recent:
/// the layout's key moves to the end, and the oldest beyond `POSITIONS_KEPT`
/// go (`settings-format.md` 4). `false` when this place is already the most
/// recent one, so nothing is written - the palette closes the same way most
/// days, and a file rewritten on every close would be a file the tester's own
/// edits race against.
fn set_position(document: &mut DocumentMut, layout: &str, at: Point) -> bool {
    let already = document
        .get("palette")
        .and_then(Item::as_table_like)
        .and_then(|palette| palette.get("position"))
        .and_then(Item::as_table_like)
        .and_then(|positions| positions.iter().last())
        .is_some_and(|(key, item)| {
            key == layout && position_of(key, item).map(|(_, place)| place) == Some(at)
        });
    if already {
        return false;
    }
    // A table of its own when missing, or when a single value stands where a
    // table belongs - named when the file was read, as for any other change.
    if !document
        .get("palette")
        .is_some_and(|item| item.as_table_like().is_some())
    {
        document.insert("palette", Item::Table(Table::new()));
    }
    let Some(palette) = document
        .get_mut("palette")
        .and_then(Item::as_table_like_mut)
    else {
        return false;
    };
    if !palette
        .get("position")
        .is_some_and(|item| item.as_table_like().is_some())
    {
        // In a palette written in one line this becomes a table in that line
        // too - `toml_edit` turns it into one on the way in.
        palette.insert("position", Item::Table(Table::new()));
    }
    let Some(positions) = palette
        .get_mut("position")
        .and_then(Item::as_table_like_mut)
    else {
        return false;
    };
    let mut place = toml_edit::InlineTable::new();
    place.insert("x", Value::from(i64::from(at.x)));
    place.insert("y", Value::from(i64::from(at.y)));
    positions.remove(layout);
    positions.insert(layout, Item::Value(Value::InlineTable(place)));
    while positions.len() > POSITIONS_KEPT {
        let Some(oldest) = positions.iter().next().map(|(key, _)| key.to_owned()) else {
            break;
        };
        positions.remove(&oldest);
    }
    true
}

/// Puts one change of a single key into the document - every change but a
/// place, which has a table of its own.
fn set_key(document: &mut DocumentMut, change: &SettingChange) -> bool {
    let Some((table_key, key)) = place_of(change) else {
        return false;
    };
    let current = document
        .get(table_key)
        .and_then(Item::as_table_like)
        .and_then(|table| table.get(key));
    let Some((same, new)) = compared(change, current) else {
        return false;
    };
    if same {
        return false;
    }
    match new {
        Some(new) => put(document, table_key, key, new),
        None => take_out(document, table_key, key),
    }
    true
}

/// Whether the file already holds a change, and the value to write when it does
/// not - none where the change removes the key.
fn compared(change: &SettingChange, current: Option<&Item>) -> Option<(bool, Option<Value>)> {
    let compared: (bool, Option<Value>) = match change {
        SettingChange::Pack(pack) => (
            current.and_then(Item::as_str) == Some(pack.as_str()),
            Some(Value::from(pack.as_str())),
        ),
        SettingChange::Compact(compact) => (
            current.and_then(Item::as_bool) == Some(*compact),
            Some(Value::from(*compact)),
        ),
        SettingChange::ShortcutList(open) => (
            current.and_then(Item::as_bool) == Some(*open),
            Some(Value::from(*open)),
        ),
        SettingChange::Clearing(clearing) => (
            current.and_then(Item::as_str).and_then(clearing_named) == Some(*clearing),
            Some(Value::from(clearing_word(*clearing))),
        ),
        // Read back through the grammar, so `alt + shift + n` the tester
        // wrote is the same shortcut as `Alt+Shift+N` and stays as written.
        SettingChange::Shortcut {
            chord: Some(chord), ..
        } => (
            current
                .and_then(Item::as_str)
                .is_some_and(|text| HotkeyChord::parse(text) == Ok(*chord)),
            Some(Value::from(chord.text())),
        ),
        // A restore removes the key, so it is already so when there is no key
        // - including when the table itself is a single value (named when the
        // file was read) and so holds no key at all.
        SettingChange::Shortcut { chord: None, .. } => (current.is_none(), None),
        SettingChange::WelcomeDone => (
            current.and_then(Item::as_bool) == Some(true),
            Some(Value::from(true)),
        ),
        // Read back the way it is read at start, so a list the tester wrote on
        // one line, or longer than the tool keeps, is the same list.
        SettingChange::Recent(recent) => (
            current.and_then(recent_of).as_ref() == Some(recent),
            Some(recent_array(recent)),
        ),
        // Compared as written: a path is the tester's text, and two spellings
        // of one folder are two values of the key. Stopping removes the key - a
        // value that did not read as a path with it (`D175`).
        SettingChange::TeamFolder(Some(folder)) => (
            current.and_then(Item::as_str) == Some(folder.as_str()),
            Some(Value::from(folder.as_str())),
        ),
        SettingChange::Language(Some(code)) => (
            current.and_then(Item::as_str) == Some(code.as_str()),
            Some(Value::from(code.as_str())),
        ),
        SettingChange::Theme(theme) => (
            current.and_then(Item::as_str) == Some(theme.as_str()),
            Some(Value::from(theme.as_str())),
        ),
        SettingChange::TextSize(size) | SettingChange::WindowSize(size) => (
            current.and_then(Item::as_integer) == Some(i64::from(*size)),
            Some(Value::from(i64::from(*size))),
        ),
        SettingChange::TeamFolder(None) | SettingChange::Language(None) => {
            (current.is_none(), None)
        }
        SettingChange::Assistants(yes) | SettingChange::SidebarCollapsed(yes) => (
            current.and_then(Item::as_bool) == Some(*yes),
            Some(Value::from(*yes)),
        ),
        // Not one key - `set` takes them before this, and `place_of` has already
        // answered `None` for them.
        SettingChange::Position { .. }
        | SettingChange::DefaultShortcuts
        | SettingChange::Used(_)
        | SettingChange::SupportAsked => return None,
    };
    Some(compared)
}

/// Removes a key from its table, and leaves a table that is not there alone.
pub(super) fn take_out(document: &mut DocumentMut, table_key: &str, key: &str) {
    let inline = document
        .get(table_key)
        .and_then(Item::as_value)
        .is_some_and(Value::is_inline_table);
    if let Some(table) = document
        .get_mut(table_key)
        .and_then(Item::as_table_like_mut)
    {
        remove_keeping_comments(table, key, inline);
    }
}

/// Writes a value under a key, in a table made for it where there is none.
pub(super) fn put(document: &mut DocumentMut, table_key: &str, key: &str, new: Value) {
    if let Some(table) = document
        .get_mut(table_key)
        .and_then(Item::as_table_like_mut)
    {
        replace_in(table, key, new);
        return;
    }
    // Missing, or a single value where a table belongs. The second was
    // named when the file was read (`SettingsNote::NotATable`), and the
    // tester has now changed a setting inside it.
    let mut table = Table::new();
    table.insert(key, Item::Value(new));
    document.insert(table_key, Item::Table(table));
}

/// The table and the key a change is written to - `None` for a place, which
/// is a key in a table inside `[palette]` (`set_position`), and for a change
/// of more keys than one (`set`).
fn place_of(change: &SettingChange) -> Option<(&'static str, &'static str)> {
    match change {
        SettingChange::Pack(_) => Some(("palette", "pack")),
        SettingChange::Compact(_) => Some(("palette", "compact")),
        SettingChange::Clearing(_) => Some(("palette", "clearing")),
        SettingChange::ShortcutList(_) => Some(("palette", "shortcut-list")),
        SettingChange::Shortcut { action, .. } => Some(("shortcuts", action.id())),
        SettingChange::WelcomeDone => Some(("welcome", "done")),
        SettingChange::Recent(_) => Some(("find", "recent")),
        SettingChange::TeamFolder(_) => Some(("packs", "team-folder")),
        SettingChange::Language(_) => Some(("interface", "language")),
        SettingChange::Theme(_) => Some(("interface", "theme")),
        SettingChange::TextSize(_) => Some(("interface", "text-size")),
        SettingChange::WindowSize(_) => Some(("interface", "window-size")),
        SettingChange::SidebarCollapsed(_) => Some(("interface", "sidebar-collapsed")),
        SettingChange::Assistants(_) => Some(("assistants", "allowed")),
        SettingChange::Position { .. }
        | SettingChange::DefaultShortcuts
        | SettingChange::Used(_)
        | SettingChange::SupportAsked => None,
    }
}

/// The list as the file holds it: one reference per line, because eight side
/// by side make a line some three hundred characters long.
fn recent_array(recent: &[ValueKey]) -> Value {
    let mut array = Array::new();
    for key in recent {
        array.push(key.text());
    }
    if !array.is_empty() {
        for value in array.iter_mut() {
            value.decor_mut().set_prefix("\n    ");
        }
        array.set_trailing_comma(true);
        array.set_trailing("\n");
    }
    Value::Array(array)
}

/// Removes one key, and hands the lines written above it - comments, blank
/// lines - to the key that follows, so they stay where the tester put them.
///
/// `toml_edit` keeps a comment above a key in that KEY's decoration, so a
/// plain removal would take `# marking results` away with the first of the
/// three keys it heads. Only the whole lines move: the indentation of the
/// removed key's own line is its own and would double the next one's.
///
/// ⚠️ With no key after it in the table, the lines go with the key: they
/// stood directly above the one setting the tester asked to remove, and there
/// is no other key they could belong to (`settings-format.md` 4).
///
/// In a table written in one line the blank before `}` belongs to the LAST
/// value, so removing the last entry would leave `"Alt+Shift+K"}` - valid,
/// and not what the tester wrote. The entry before it takes that blank over.
fn remove_keeping_comments(table: &mut dyn TableLike, key: &str, inline: bool) {
    let lines_above = table
        .key(key)
        .and_then(|found| found.leaf_decor().prefix())
        .and_then(|prefix| prefix.as_str())
        .map(|prefix| {
            prefix
                .rfind('\n')
                .map_or("", |end| &prefix[..=end])
                .to_owned()
        })
        .unwrap_or_default();
    let blank_before_brace = table
        .get(key)
        .and_then(Item::as_value)
        .and_then(|value| value.decor().suffix())
        .and_then(|suffix| suffix.as_str())
        .map(str::to_owned);
    let (previous, next) = {
        let keys: Vec<&str> = table.iter().map(|(name, _)| name).collect();
        let at = keys.iter().position(|name| *name == key);
        (
            at.and_then(|at| at.checked_sub(1))
                .and_then(|before| keys.get(before))
                .map(|name| (*name).to_owned()),
            at.and_then(|at| keys.get(at + 1))
                .map(|name| (*name).to_owned()),
        )
    };
    table.remove(key);
    if inline
        && next.is_none()
        && let Some(blank) = blank_before_brace
        && let Some(value) = previous
            .as_deref()
            .and_then(|name| table.get_mut(name))
            .and_then(Item::as_value_mut)
    {
        value.decor_mut().set_suffix(blank);
    }
    if lines_above.is_empty() {
        return;
    }
    if let Some(mut following) = next.as_deref().and_then(|name| table.key_mut(name)) {
        let decor = following.leaf_decor_mut();
        let theirs = decor
            .prefix()
            .and_then(|prefix| prefix.as_str())
            .unwrap_or_default()
            .to_owned();
        decor.set_prefix(format!("{lines_above}{theirs}"));
    }
}

/// Replaces one key's value, keeping what surrounds it - the spaces and the
/// comment after it are the tester's.
fn replace_in(table: &mut dyn TableLike, key: &str, mut new: Value) {
    match table.get_mut(key) {
        Some(item) => match item.as_value_mut() {
            Some(old) => {
                *new.decor_mut() = old.decor().clone();
                *old = new;
            }
            None => *item = Item::Value(new),
        },
        None => {
            table.insert(key, Item::Value(new));
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use crate::settings_file::SettingsFile;
    use crate::settings_file::test_kit::{Scratch, full_path, key, layout, read};
    use nkb_app::{
        Clearing, POSITIONS_KEPT, SaveError, SettingChange, Settings, SettingsLoad, SettingsNote,
        SettingsStore,
    };
    use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};
    use nkb_core::screens::Point;

    #[test]
    fn a_first_save_writes_the_schema_and_a_table_of_its_own() {
        let scratch = Scratch::new("first-save");
        let store = scratch.store();
        assert_eq!(store.save(&SettingChange::Compact(true)), Ok(()));
        assert_eq!(scratch.text(), "schema = 1\n\n[palette]\ncompact = true\n");
        assert_eq!(
            store.save(&SettingChange::Pack(String::from("unicode-text"))),
            Ok(())
        );
        assert_eq!(
            read(&store),
            (
                Settings {
                    pack: Some(String::from("unicode-text")),
                    compact: Some(true),
                    clearing: None,
                    shortcuts: Vec::new(),
                    ..Settings::default()
                },
                Vec::new()
            )
        );
        assert!(scratch.leftovers().is_empty(), "{:?}", scratch.leftovers());
    }

    #[test]
    fn a_save_changes_one_key_and_keeps_every_other_byte_of_a_hand_written_file() {
        // 🔴 Comments, a blank line, a key from a newer version, a trailing
        // comment on the very value being replaced, and CRLF throughout - all
        // of it the tester's, all of it back after the save.
        let scratch = Scratch::new("hand-written");
        scratch.write(concat!(
            "# my settings\r\n",
            "schema = 1\r\n",
            "\r\n",
            "[palette]\r\n",
            "pack = \"whitespace\"   # the one I use\r\n",
            "later = 7\r\n",
            "\r\n",
            "[future]\r\n",
            "x = 1\r\n",
        ));
        assert_eq!(
            scratch
                .store()
                .save(&SettingChange::Pack(String::from("unicode-text"))),
            Ok(())
        );
        assert_eq!(
            scratch.text(),
            concat!(
                "# my settings\r\n",
                "schema = 1\r\n",
                "\r\n",
                "[palette]\r\n",
                "pack = \"unicode-text\"   # the one I use\r\n",
                "later = 7\r\n",
                "\r\n",
                "[future]\r\n",
                "x = 1\r\n",
            )
        );
    }

    #[test]
    fn a_setting_in_an_inline_table_stays_in_it() {
        let scratch = Scratch::new("inline");
        scratch.write("schema = 1\npalette = { pack = \"whitespace\" }\n");
        assert_eq!(scratch.store().save(&SettingChange::Compact(true)), Ok(()));
        assert_eq!(
            read(&scratch.store()).0,
            Settings {
                pack: Some(String::from("whitespace")),
                compact: Some(true),
                clearing: None,
                shortcuts: Vec::new(),
                ..Settings::default()
            }
        );
        assert!(
            scratch.text().contains("palette = {"),
            "the tester's inline table became something else: {}",
            scratch.text()
        );
    }

    /// `D101`: the way of clearing is a word, read and written through one
    /// table - `line` and `none` both ways, a word in another case or another
    /// type named and replaced by the default, and the word already there not
    /// written again.
    #[test]
    fn the_way_of_clearing_is_a_word_both_ways_and_a_wrong_one_is_named() {
        let scratch = Scratch::new("clearing");
        let store = scratch.store();
        assert_eq!(store.save(&SettingChange::Clearing(Clearing::Keep)), Ok(()));
        assert_eq!(
            scratch.text(),
            "schema = 1\n\n[palette]\nclearing = \"none\"\n"
        );
        assert_eq!(read(&store).0.clearing, Some(Clearing::Keep));
        assert_eq!(store.save(&SettingChange::Clearing(Clearing::Line)), Ok(()));
        assert_eq!(
            scratch.text(),
            "schema = 1\n\n[palette]\nclearing = \"line\"\n"
        );
        assert_eq!(read(&store).0.clearing, Some(Clearing::Line));

        for wrong in ["\"Line\"", "\"cursor\"", "true", "1"] {
            scratch.write(&format!("schema = 1\n[palette]\nclearing = {wrong}\n"));
            let (settings, notes) = read(&store);
            assert_eq!(settings.clearing, None, "{wrong}");
            assert_eq!(
                notes,
                vec![SettingsNote::NotAClearing {
                    key: String::from("palette.clearing")
                }],
                "{wrong}"
            );
        }

        // Already so: a read-only file takes the "save" of the word it holds.
        scratch.write("schema = 1\n[palette]\nclearing = \"none\"\n");
        let mut permissions = std::fs::metadata(scratch.file())
            .expect("the file is there")
            .permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(scratch.file(), permissions).expect("read-only");
        assert_eq!(store.save(&SettingChange::Clearing(Clearing::Keep)), Ok(()));
        assert_eq!(
            store.save(&SettingChange::Clearing(Clearing::Line)),
            Err(SaveError::Unwritable)
        );
    }

    /// `D123`: the fold of the palette's list of shortcuts is `true` or
    /// `false` both ways, and anything else is named and left to the default.
    #[test]
    fn the_shortcut_list_is_true_or_false_both_ways_and_anything_else_is_named() {
        let scratch = Scratch::new("shortcut-list");
        let store = scratch.store();
        assert_eq!(store.save(&SettingChange::ShortcutList(false)), Ok(()));
        assert_eq!(
            scratch.text(),
            "schema = 1\n\n[palette]\nshortcut-list = false\n"
        );
        assert_eq!(read(&store).0.shortcut_list, Some(false));
        assert_eq!(store.save(&SettingChange::ShortcutList(true)), Ok(()));
        assert_eq!(read(&store).0.shortcut_list, Some(true));

        for wrong in ["\"false\"", "0", "\"open\""] {
            scratch.write(&format!("schema = 1\n[palette]\nshortcut-list = {wrong}\n"));
            let (settings, notes) = read(&store);
            assert_eq!(settings.shortcut_list, None, "{wrong}");
            assert_eq!(
                notes,
                vec![SettingsNote::NotTrueOrFalse {
                    key: String::from("palette.shortcut-list")
                }],
                "{wrong}"
            );
        }
    }

    #[test]
    fn a_change_that_is_already_in_the_file_does_not_write() {
        // Proven with a read-only file: a write would fail, so success means
        // nothing was attempted.
        let scratch = Scratch::new("unchanged");
        scratch.write("schema = 1\n[palette]\ncompact = true\n");
        let mut permissions = std::fs::metadata(scratch.file())
            .expect("the file is there")
            .permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(scratch.file(), permissions).expect("read-only");

        assert_eq!(
            scratch.store().save(&SettingChange::Compact(true)),
            Ok(()),
            "a change already in the file was written anyway"
        );
        assert_eq!(
            scratch.store().save(&SettingChange::Compact(false)),
            Err(SaveError::Unwritable),
            "a read-only file is a place that cannot be written - the tester's lock holds"
        );
        assert_eq!(scratch.text(), "schema = 1\n[palette]\ncompact = true\n");
        assert!(scratch.leftovers().is_empty(), "{:?}", scratch.leftovers());
    }

    /// `D175`: the window writes the key into `[packs]`, made when missing, and
    /// reads it back as the same folder. A second save of the same folder writes
    /// nothing, and stopping removes the key and keeps what stands around it.
    #[test]
    fn the_team_folder_is_written_read_back_and_removed() {
        let scratch = Scratch::new("team-folder-write");
        scratch.write("schema = 1\n# the team's packs\n[palette]\ncompact = true\n");
        let store = scratch.store();
        let folder = SettingChange::TeamFolder(Some(full_path()));
        assert_eq!(store.save(&folder), Ok(()));
        let (settings, notes) = read(&store);
        assert_eq!(settings.team_folder, Some(full_path()));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(settings.compact, Some(true), "the other keys stayed");

        let written = scratch.bytes();
        assert_eq!(store.save(&folder), Ok(()));
        assert_eq!(
            scratch.bytes(),
            written,
            "the same folder was written again"
        );

        assert_eq!(store.save(&SettingChange::TeamFolder(None)), Ok(()));
        let (settings, _) = read(&store);
        assert_eq!(settings.team_folder, None);
        assert!(
            scratch.text().contains("# the team's packs"),
            "{}",
            scratch.text()
        );
        assert!(
            !scratch.text().contains("team-folder"),
            "{}",
            scratch.text()
        );
    }

    /// Stopping the team folder clears a value nobody could read - the case the
    /// settings cannot see, which is why the window asks the store every time.
    #[test]
    fn stopping_the_team_folder_removes_a_value_that_did_not_read() {
        let scratch = Scratch::new("team-folder-unread");
        scratch.write("schema = 1\n[packs]\nteam-folder = \"qa-packs\"\n");
        let store = scratch.store();
        assert_eq!(read(&store).0.team_folder, None);
        assert_eq!(store.save(&SettingChange::TeamFolder(None)), Ok(()));
        let (settings, notes) = read(&store);
        assert_eq!(settings.team_folder, None);
        assert!(
            notes.is_empty(),
            "the value that did not read is still there: {notes:?}"
        );
    }

    /// `D224`, `D226`: each choice of the settings is written into a
    /// table of its own and read back, the same choice again writes nothing,
    /// and following the system takes even a value nobody could read away.
    #[test]
    fn the_choices_of_the_settings_are_written_and_read_back() {
        let scratch = Scratch::new("settings-choices");
        scratch.write("schema = 1\n# mine\n[interface]\nlanguage = \"xx\" # which?\n");
        let store = scratch.store();
        let language = |code: Option<&str>| SettingChange::Language(code.map(str::to_owned));
        assert_eq!(store.save(&language(Some("pl"))), Ok(()));
        assert_eq!(store.save(&SettingChange::Assistants(true)), Ok(()));
        let written = scratch.text();
        assert!(written.contains("language = \"pl\" # which?"), "{written}");
        assert!(
            written.contains("[assistants]\nallowed = true"),
            "{written}"
        );
        let (settings, notes) = read(&store);
        assert_eq!(settings.language.as_deref(), Some("pl"));
        assert_eq!(settings.assistants, Some(true));
        assert!(notes.is_empty(), "{notes:?}");

        assert_eq!(store.save(&language(Some("pl"))), Ok(()));
        assert_eq!(store.save(&SettingChange::Assistants(true)), Ok(()));
        assert_eq!(
            scratch.text(),
            written,
            "the same choices were written again"
        );

        assert_eq!(store.save(&SettingChange::Assistants(false)), Ok(()));
        assert_eq!(store.save(&language(None)), Ok(()));
        let (settings, _) = read(&store);
        assert_eq!(
            (settings.language, settings.assistants),
            (None, Some(false))
        );

        scratch.write("schema = 1\n[interface]\nlanguage = 5\n");
        assert_eq!(store.save(&language(None)), Ok(()));
        assert!(!scratch.text().contains("language"), "{}", scratch.text());
    }

    /// `D228`: the look of the windows is written as the settings page offers
    /// it, and a value nobody could read is replaced by the next choice.
    #[test]
    fn the_theme_and_the_sizes_are_written_and_read_back() {
        let scratch = Scratch::new("look-written");
        scratch.write("schema = 1\n[interface]\ntheme = \"no-such-theme\" # mine\n");
        let store = scratch.store();
        for change in [
            SettingChange::Theme(String::from("plum")),
            SettingChange::TextSize(130),
            SettingChange::WindowSize(80),
            SettingChange::SidebarCollapsed(true),
        ] {
            assert_eq!(store.save(&change), Ok(()));
            let written = scratch.text();
            assert_eq!(store.save(&change), Ok(()));
            assert_eq!(scratch.text(), written, "written twice: {change:?}");
        }
        let (settings, notes) = read(&store);
        assert_eq!(settings.theme.as_deref(), Some("plum"));
        assert_eq!(settings.text_size, Some(130));
        assert_eq!(settings.window_size, Some(80));
        assert_eq!(settings.sidebar_collapsed, Some(true));
        assert!(notes.is_empty(), "{notes:?}");
        assert!(scratch.text().contains("theme = \"plum\" # mine"));
    }

    #[test]
    fn a_saved_change_leaves_the_shortcuts_the_tester_wrote() {
        let scratch = Scratch::new("shortcuts-kept");
        let written = "schema = 1\n\n[shortcuts]\n# mine\nnext-value = \"Ctrl+Alt+Win+N\"\n";
        scratch.write(written);
        assert_eq!(scratch.store().save(&SettingChange::Compact(true)), Ok(()));
        let text = scratch.text();
        assert!(text.starts_with(written), "{text}");
        assert!(text.contains("compact = true"), "{text}");
    }

    fn recorded(action: HotkeyAction, text: &str) -> SettingChange {
        SettingChange::Shortcut {
            action,
            chord: Some(HotkeyChord::parse(text).expect("the test's chord reads")),
        }
    }

    fn restored(action: HotkeyAction) -> SettingChange {
        SettingChange::Shortcut {
            action,
            chord: None,
        }
    }

    fn make_read_only(scratch: &Scratch) {
        let mut permissions = std::fs::metadata(scratch.file())
            .expect("the file is there")
            .permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(scratch.file(), permissions).expect("read-only");
    }

    /// All of them at once, whatever a value of one of them was - and nothing a
    /// newer version wrote, and not a word of the tester's.
    #[test]
    fn the_default_shortcuts_take_out_every_key_this_version_knows_and_no_other() {
        let scratch = Scratch::new("shortcuts-default");
        scratch.write(concat!(
            "schema = 1\n\n[palette]\npack = \"emails\"\n\n[shortcuts]\n",
            "next-value = \"Ctrl+Alt+Win+N\"\n",
            "skip-value = 7\n",
            "# from a newer version\n",
            "of-tomorrow = \"Ctrl+Alt+Win+T\" # kept\n",
            "restart-pack = \"nonsense\"\n",
        ));
        let store = scratch.store();
        assert_eq!(store.save(&SettingChange::DefaultShortcuts), Ok(()));
        let left = scratch.text();
        assert_eq!(
            left,
            concat!(
                "schema = 1\n\n[palette]\npack = \"emails\"\n\n[shortcuts]\n",
                "# from a newer version\n",
                "of-tomorrow = \"Ctrl+Alt+Win+T\" # kept\n",
            )
        );
        assert!(read(&store).0.shortcuts.is_empty());
        // With nothing left to take out the file is not touched.
        make_read_only(&scratch);
        assert_eq!(store.save(&SettingChange::DefaultShortcuts), Ok(()));
        assert_eq!(scratch.text(), left);
    }

    #[test]
    fn a_recorded_shortcut_is_written_in_its_own_table_and_reads_back() {
        let scratch = Scratch::new("shortcut-first");
        assert_eq!(
            scratch
                .store()
                .save(&recorded(HotkeyAction::NextValue, "win+ctrl+alt+n")),
            Ok(())
        );
        // In the order the core writes a chord, whatever order it was given in.
        assert_eq!(
            scratch.text(),
            "schema = 1\n\n[shortcuts]\nnext-value = \"Ctrl+Alt+Win+N\"\n"
        );
        assert_eq!(
            read(&scratch.store()).0.shortcuts,
            vec![(
                HotkeyAction::NextValue,
                HotkeyChord::parse("Ctrl+Alt+Win+N").expect("reads")
            )]
        );
    }

    #[test]
    fn a_recorded_shortcut_replaces_one_value_and_keeps_every_other_byte() {
        let scratch = Scratch::new("shortcut-replace");
        scratch.write(concat!(
            "schema = 1\r\n",
            "\r\n",
            "[shortcuts]\r\n",
            "# moving through the pack\r\n",
            "next-value = \"Ctrl+Alt+Win+N\"   # left hand\r\n",
            "previous-value = \"Ctrl+Alt+Win+P\"\r\n",
        ));
        assert_eq!(
            scratch
                .store()
                .save(&recorded(HotkeyAction::NextValue, "Alt+Shift+M")),
            Ok(())
        );
        assert_eq!(
            scratch.text(),
            concat!(
                "schema = 1\r\n",
                "\r\n",
                "[shortcuts]\r\n",
                "# moving through the pack\r\n",
                "next-value = \"Alt+Shift+M\"   # left hand\r\n",
                "previous-value = \"Ctrl+Alt+Win+P\"\r\n",
            )
        );
    }

    #[test]
    fn a_shortcut_the_file_already_holds_in_any_spelling_is_not_written() {
        // Read-only, so success proves no write was attempted - and the
        // tester's own spelling stays.
        let scratch = Scratch::new("shortcut-same");
        let written = "schema = 1\n[shortcuts]\nnext-value = \"shift + ALT + m\"\n";
        scratch.write(written);
        make_read_only(&scratch);
        assert_eq!(
            scratch
                .store()
                .save(&recorded(HotkeyAction::NextValue, "Alt+Shift+M")),
            Ok(()),
            "the same shortcut in another spelling was written anyway"
        );
        assert_eq!(
            scratch.store().save(&restored(HotkeyAction::PreviousValue)),
            Ok(()),
            "restoring a shortcut the file does not name was written anyway"
        );
        assert_eq!(
            scratch
                .store()
                .save(&recorded(HotkeyAction::NextValue, "Alt+Shift+Q")),
            Err(SaveError::Unwritable),
            "a real change to a read-only file must be refused"
        );
        assert_eq!(scratch.text(), written);
    }

    #[test]
    fn a_restore_removes_the_key_and_the_lines_above_it_move_to_the_next() {
        // 🔴 The comment above the first key heads the whole group. Without the
        // move it would leave with the key it happens to stand above.
        let scratch = Scratch::new("shortcut-restore");
        scratch.write(concat!(
            "schema = 1\n",
            "\n",
            "[shortcuts]\n",
            "\n",
            "# marking results\n",
            "  mark-ok = \"Ctrl+Alt+Win+1\"   # works\n",
            "  mark-problem = \"Ctrl+Alt+Win+2\"\n",
            "\n",
            "[palette]\n",
            "compact = true\n",
        ));
        assert_eq!(
            scratch.store().save(&restored(HotkeyAction::MarkOk)),
            Ok(())
        );
        assert_eq!(
            scratch.text(),
            concat!(
                "schema = 1\n",
                "\n",
                "[shortcuts]\n",
                "\n",
                "# marking results\n",
                "  mark-problem = \"Ctrl+Alt+Win+2\"\n",
                "\n",
                "[palette]\n",
                "compact = true\n",
            )
        );
        // The last key takes its own lines with it, and nothing else moves.
        assert_eq!(
            scratch.store().save(&restored(HotkeyAction::MarkProblem)),
            Ok(())
        );
        assert_eq!(
            scratch.text(),
            "schema = 1\n\n[shortcuts]\n\n[palette]\ncompact = true\n"
        );
        assert!(read(&scratch.store()).0.shortcuts.is_empty());
        assert!(scratch.leftovers().is_empty(), "{:?}", scratch.leftovers());
    }

    #[test]
    fn a_restore_of_a_value_that_did_not_read_clears_it() {
        // The key a restore exists for: the palette named it at start and fell
        // back to the default, and the tester asks for that default.
        let scratch = Scratch::new("shortcut-garbage");
        scratch.write("schema = 1\n[shortcuts]\nrepeat-last = 5\nnext-value = \"Alt+Shift+M\"\n");
        assert_eq!(
            scratch.store().save(&restored(HotkeyAction::RepeatLast)),
            Ok(())
        );
        assert_eq!(
            scratch.text(),
            "schema = 1\n[shortcuts]\nnext-value = \"Alt+Shift+M\"\n"
        );
        assert!(read(&scratch.store()).1.is_empty());
    }

    #[test]
    fn shortcuts_in_an_inline_table_or_dotted_keys_keep_that_form() {
        let scratch = Scratch::new("shortcut-forms");
        scratch.write("schema = 1\nshortcuts = { next-value = \"Alt+Shift+M\", repeat-last = \"Alt+Shift+Q\" }\n");
        assert_eq!(
            scratch
                .store()
                .save(&recorded(HotkeyAction::NextValue, "Alt+Shift+K")),
            Ok(())
        );
        assert_eq!(
            scratch.store().save(&restored(HotkeyAction::RepeatLast)),
            Ok(())
        );
        assert_eq!(
            scratch.text(),
            "schema = 1\nshortcuts = { next-value = \"Alt+Shift+K\" }\n"
        );

        scratch.write("schema = 1\nshortcuts.next-value = \"Alt+Shift+M\"\nshortcuts.repeat-last = \"Alt+Shift+Q\"\n");
        assert_eq!(
            scratch.store().save(&restored(HotkeyAction::NextValue)),
            Ok(())
        );
        assert_eq!(
            scratch.text(),
            "schema = 1\nshortcuts.repeat-last = \"Alt+Shift+Q\"\n"
        );
    }

    #[test]
    fn a_single_value_where_the_shortcuts_belong_is_left_by_a_restore_and_replaced_by_a_record() {
        let scratch = Scratch::new("shortcut-not-a-table");
        scratch.write("schema = 1\nshortcuts = \"Alt+Shift+N\"\n");
        make_read_only(&scratch);
        assert_eq!(
            scratch.store().save(&restored(HotkeyAction::NextValue)),
            Ok(()),
            "a restore found a key inside a single value"
        );
        let mut permissions = std::fs::metadata(scratch.file())
            .expect("the file is there")
            .permissions();
        #[allow(
            clippy::permissions_set_readonly_false,
            reason = "the test undoes its own lock"
        )]
        permissions.set_readonly(false);
        std::fs::set_permissions(scratch.file(), permissions).expect("writable again");
        assert_eq!(
            scratch
                .store()
                .save(&recorded(HotkeyAction::NextValue, "Alt+Shift+M")),
            Ok(())
        );
        assert_eq!(
            read(&scratch.store()).0.shortcuts,
            vec![(
                HotkeyAction::NextValue,
                HotkeyChord::parse("Alt+Shift+M").expect("reads")
            )]
        );
    }

    #[test]
    fn a_single_value_where_the_table_belongs_is_named_and_replaced_only_by_a_change() {
        let scratch = Scratch::new("not-a-table");
        scratch.write("schema = 1\npalette = 5\n");
        assert_eq!(
            read(&scratch.store()).1,
            vec![SettingsNote::NotATable {
                key: String::from("palette")
            }]
        );
        assert_eq!(scratch.store().save(&SettingChange::Compact(true)), Ok(()));
        assert_eq!(read(&scratch.store()).0.compact, Some(true));
    }

    fn placed(text: &str, x: i32, y: i32) -> SettingChange {
        SettingChange::Position {
            layout: layout(text),
            at: Point { x, y },
        }
    }

    #[test]
    fn a_place_is_written_under_its_layout_in_a_table_of_its_own_and_reads_back() {
        let scratch = Scratch::new("position");
        let store = scratch.store();
        assert_eq!(store.save(&SettingChange::Compact(true)), Ok(()));
        assert_eq!(
            store.save(&placed("1920x1080@-1920,0 2560x1440@0,0", -1500, 40)),
            Ok(())
        );
        assert_eq!(
            scratch.text(),
            "schema = 1\n\n[palette]\ncompact = true\n\n[palette.position]\n\"1920x1080@-1920,0 2560x1440@0,0\" = { x = -1500, y = 40 }\n"
        );
        let (settings, notes) = read(&store);
        assert_eq!(notes, Vec::new());
        assert_eq!(
            settings.positions,
            vec![(
                layout("1920x1080@-1920,0 2560x1440@0,0"),
                Point { x: -1500, y: 40 }
            )]
        );
        assert!(scratch.leftovers().is_empty(), "{:?}", scratch.leftovers());
    }

    #[test]
    fn the_same_place_already_the_most_recent_does_not_write() {
        // Proven with a read-only file, as for any other change.
        let scratch = Scratch::new("position-unchanged");
        assert_eq!(
            scratch.store().save(&placed("1920x1080@0,0", 10, 20)),
            Ok(())
        );
        make_read_only(&scratch);
        assert_eq!(
            scratch.store().save(&placed("1920x1080@0,0", 10, 20)),
            Ok(())
        );
        assert_eq!(
            scratch.store().save(&placed("1920x1080@0,0", 11, 20)),
            Err(SaveError::Unwritable)
        );
    }

    #[test]
    fn a_layout_used_again_moves_to_the_end_and_the_oldest_beyond_the_limit_goes() {
        let scratch = Scratch::new("position-limit");
        let store = scratch.store();
        let nth = |n: usize| format!("1000x1000@{},0", n * 1000);
        for n in 0..=POSITIONS_KEPT {
            let x = i32::try_from(n * 1000 + 10).expect("small");
            assert_eq!(store.save(&placed(&nth(n), x, 10)), Ok(()));
        }
        let kept = |store: &SettingsFile| {
            read(store)
                .0
                .positions
                .into_iter()
                .map(|(layout, _)| layout.text())
                .collect::<Vec<_>>()
        };
        let after = kept(&store);
        assert_eq!(after.len(), POSITIONS_KEPT);
        assert_eq!(after.first(), Some(&nth(1)), "the oldest went");

        // The same place on a layout that is not the most recent moves it.
        assert_eq!(store.save(&placed(&nth(5), 5010, 10)), Ok(()));
        let after = kept(&store);
        assert_eq!(after.last(), Some(&nth(5)));
        assert_eq!(after.len(), POSITIONS_KEPT);
        assert_eq!(after.iter().filter(|text| **text == nth(5)).count(), 1);
    }

    #[test]
    fn a_place_in_a_palette_written_in_one_line_stays_in_that_line() {
        let scratch = Scratch::new("position-inline");
        scratch.write("schema = 1\npalette = { pack = \"whitespace\" }\n");
        assert_eq!(
            scratch.store().save(&placed("1920x1080@0,0", 10, 20)),
            Ok(())
        );
        let text = scratch.text();
        // Still one line - `toml_edit` leaves the blank the pack had before the
        // brace in front of the new comma, which is valid and the tester's own.
        assert!(text.contains("palette = { pack = \"whitespace\""), "{text}");
        assert!(
            text.contains("position = { \"1920x1080@0,0\" = { x = 10, y = 20 } }"),
            "{text}"
        );
        assert!(!text.contains("[palette"), "{text}");
        let (settings, notes) = read(&scratch.store());
        assert_eq!(notes, Vec::new());
        assert_eq!(settings.pack.as_deref(), Some("whitespace"));
        assert_eq!(settings.positions.len(), 1);
    }

    #[test]
    fn the_welcome_closed_is_remembered_in_a_table_of_its_own() {
        let scratch = Scratch::new("welcome");
        let store = scratch.store();
        assert_eq!(store.load(), SettingsLoad::Absent);
        assert_eq!(store.save(&SettingChange::WelcomeDone), Ok(()));
        assert_eq!(scratch.text(), "schema = 1\n\n[welcome]\ndone = true\n");
        assert_eq!(read(&store).0.welcome_done, Some(true));

        scratch.write("schema = 1\n[welcome]\ndone = \"yes\"\nshown = 3\n");
        let (settings, notes) = read(&store);
        assert_eq!(settings.welcome_done, None);
        assert_eq!(
            notes,
            vec![
                SettingsNote::NotTrueOrFalse {
                    key: String::from("welcome.done")
                },
                SettingsNote::UnknownKeys {
                    keys: vec![String::from("welcome.shown")]
                },
            ]
        );
    }

    /// `UX-GUI-016`: one reference per line, in a table of its own, read back
    /// as written - and a list already in the file is not written again.
    #[test]
    fn the_recent_values_are_one_list_in_a_table_of_their_own_and_read_back() {
        let scratch = Scratch::new("recent");
        let store = scratch.store();
        let recent = vec![
            key("locale-pl", "pesel-valid"),
            key("whitespace", "trailing-space"),
        ];
        assert_eq!(store.save(&SettingChange::Recent(recent.clone())), Ok(()));
        assert_eq!(
            scratch.text(),
            "schema = 1\n\n[find]\nrecent = [\n    \"locale-pl/pesel-valid\",\n    \
             \"whitespace/trailing-space\",\n]\n"
        );
        assert_eq!(read(&store).0.recent, recent);

        // The tester's own way of writing it is the same list, so it stays.
        let one_line = "schema = 1\n[find]\nrecent = [\"locale-pl/pesel-valid\", \
                        \"whitespace/trailing-space\"]  # mine\n";
        scratch.write(one_line);
        assert_eq!(store.save(&SettingChange::Recent(recent.clone())), Ok(()));
        assert_eq!(scratch.text(), one_line, "nothing changed, nothing written");

        // A change replaces the list and keeps the comment after it.
        let changed = vec![key("whitespace", "trailing-space")];
        assert_eq!(store.save(&SettingChange::Recent(changed.clone())), Ok(()));
        assert_eq!(read(&store).0.recent, changed);
        assert!(
            scratch.text().ends_with("]  # mine\n"),
            "{}",
            scratch.text()
        );
    }
}
