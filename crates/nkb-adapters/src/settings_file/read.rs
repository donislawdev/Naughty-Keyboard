//! What the settings file says: each table, each key this version knows, and a
//! note for everything it does not use.
//!
//! A table is one function that answers for one key, and [`TABLES`] is the list
//! of them. A key a function does not know is reported by the walk, so a new key
//! needs its line in one function and nothing else here.

use std::path::Path;

use nkb_app::{Clearing, RECENT_KEPT, Settings, SettingsNote, ShortcutUnreadable};
use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};
use nkb_core::identity::{ValueKey, is_pack_id};
use nkb_core::screens::{Layout, Point};
use toml_edit::{DocumentMut, Item};

use super::support::support_key;
use crate::language::language_named;
use crate::theme::{TEXT_SIZES, WINDOW_SIZES, theme_named};

/// What was read so far.
#[derive(Default)]
pub(super) struct Reading {
    pub(super) settings: Settings,
    /// What this version could not use, in the order it was met.
    pub(super) notes: Vec<SettingsNote>,
}

/// Reads one key of one table. `false` for a key this version does not know.
type ReadKey = fn(&mut Reading, &str, &Item) -> bool;

/// The tables of the file, in the order their notes are given.
const TABLES: [(&str, ReadKey); 8] = [
    ("packs", packs_key),
    ("find", find_key),
    ("welcome", welcome_key),
    ("palette", palette_key),
    ("shortcuts", shortcuts_key),
    ("interface", interface_key),
    ("assistants", assistants_key),
    ("support", support_key),
];

/// The settings in a document this version can use, and what was not used.
pub(super) fn settings_of(document: &DocumentMut) -> (Settings, Vec<SettingsNote>) {
    let mut reading = Reading::default();
    let mut unknown: Vec<String> = document
        .iter()
        .map(|(key, _)| key)
        .filter(|key| *key != "schema" && TABLES.iter().all(|(table, _)| table != key))
        .map(ToOwned::to_owned)
        .collect();

    for (name, read_key) in TABLES {
        let Some(item) = document.get(name) else {
            continue;
        };
        let Some(table) = item.as_table_like() else {
            reading.notes.push(SettingsNote::NotATable {
                key: name.to_owned(),
            });
            continue;
        };
        for (key, item) in table.iter() {
            if !read_key(&mut reading, key, item) {
                unknown.push(format!("{name}.{key}"));
            }
        }
    }

    if !unknown.is_empty() {
        reading
            .notes
            .push(SettingsNote::UnknownKeys { keys: unknown });
    }
    (reading.settings, reading.notes)
}

/// The table `[packs]` (`D173`): the folder a team shares.
///
/// 🔴 Only a full path is taken. A relative one would name a different folder
/// for every place the palette or `nkb` is started from - the rule
/// `locate` applies to the variables that place this file.
fn packs_key(reading: &mut Reading, key: &str, item: &Item) -> bool {
    match key {
        "team-folder" => match item.as_str() {
            Some(path) if Path::new(path).is_absolute() => {
                reading.settings.team_folder = Some(path.to_owned());
            }
            _ => reading.notes.push(SettingsNote::NotAFolderPath {
                key: String::from("packs.team-folder"),
            }),
        },
        _ => return false,
    }
    true
}

/// The table `[find]`: the values chosen lately.
fn find_key(reading: &mut Reading, key: &str, item: &Item) -> bool {
    match key {
        "recent" => match recent_of(item) {
            Some(recent) => reading.settings.recent = recent,
            None => reading.notes.push(SettingsNote::NotARecentList {
                key: String::from("find.recent"),
            }),
        },
        _ => return false,
    }
    true
}

/// The table `[welcome]`: whether the start page was left.
fn welcome_key(reading: &mut Reading, key: &str, item: &Item) -> bool {
    match key {
        "done" => reading.settings.welcome_done = reading.true_or_false("welcome.done", item),
        _ => return false,
    }
    true
}

/// The table `[palette]`: how the palette looks, where it stands and what it
/// opens.
fn palette_key(reading: &mut Reading, key: &str, item: &Item) -> bool {
    match key {
        "pack" => match item.as_str() {
            Some(pack) if is_pack_id(pack) => reading.settings.pack = Some(pack.to_owned()),
            _ => reading.notes.push(SettingsNote::NotAPackName {
                key: String::from("palette.pack"),
            }),
        },
        "compact" => reading.settings.compact = reading.true_or_false("palette.compact", item),
        "shortcut-list" => {
            reading.settings.shortcut_list = reading.true_or_false("palette.shortcut-list", item);
        }
        "clearing" => match item.as_str().and_then(clearing_named) {
            Some(clearing) => reading.settings.clearing = Some(clearing),
            None => reading.notes.push(SettingsNote::NotAClearing {
                key: String::from("palette.clearing"),
            }),
        },
        "position" => positions_of(item, &mut reading.settings.positions, &mut reading.notes),
        _ => return false,
    }
    true
}

/// The table `[shortcuts]`: a key for each action, and the chord it takes.
fn shortcuts_key(reading: &mut Reading, key: &str, item: &Item) -> bool {
    let Some(action) = HotkeyAction::from_id(key) else {
        return false;
    };
    let read = item
        .as_str()
        .ok_or(ShortcutUnreadable::NotText)
        .and_then(|text| HotkeyChord::parse(text).map_err(ShortcutUnreadable::Grammar));
    match read {
        Ok(chord) => reading.settings.shortcuts.push((action, chord)),
        Err(why) => reading.notes.push(SettingsNote::NotAShortcut {
            key: format!("shortcuts.{key}"),
            why,
        }),
    }
    true
}

/// The table `[interface]`: the language of the windows (`D224`), their theme
/// and their two sizes (`D228`).
fn interface_key(reading: &mut Reading, key: &str, item: &Item) -> bool {
    match key {
        "language" => match item.as_str().and_then(language_named) {
            Some(language) => reading.settings.language = Some(language.code.to_owned()),
            None => reading.notes.push(SettingsNote::NotALanguage {
                key: String::from("interface.language"),
            }),
        },
        "theme" => match item.as_str().and_then(theme_named) {
            Some(theme) => reading.settings.theme = Some(theme.id.to_owned()),
            None => reading.notes.push(SettingsNote::NotATheme {
                key: String::from("interface.theme"),
            }),
        },
        "text-size" => {
            reading.settings.text_size = reading.one_of("interface.text-size", item, &TEXT_SIZES);
        }
        "window-size" => {
            reading.settings.window_size =
                reading.one_of("interface.window-size", item, &WINDOW_SIZES);
        }
        "sidebar-collapsed" => {
            reading.settings.sidebar_collapsed =
                reading.true_or_false("interface.sidebar-collapsed", item);
        }
        _ => return false,
    }
    true
}

/// The table `[assistants]`: whether they may read the catalogue (`D226`).
fn assistants_key(reading: &mut Reading, key: &str, item: &Item) -> bool {
    match key {
        "allowed" => {
            reading.settings.assistants = reading.true_or_false("assistants.allowed", item);
        }
        _ => return false,
    }
    true
}

impl Reading {
    /// A key that is one of the sizes offered, and a note where it is not.
    fn one_of(&mut self, key: &str, item: &Item, sizes: &[u16]) -> Option<u16> {
        let read = item
            .as_integer()
            .and_then(|size| u16::try_from(size).ok())
            .filter(|size| sizes.contains(size));
        if read.is_none() {
            self.notes.push(SettingsNote::NotASize {
                key: key.to_owned(),
            });
        }
        read
    }

    /// A key that is `true` or `false`, and a note where it is neither.
    pub(super) fn true_or_false(&mut self, key: &str, item: &Item) -> Option<bool> {
        let read = item.as_bool();
        if read.is_none() {
            self.notes.push(SettingsNote::NotTrueOrFalse {
                key: key.to_owned(),
            });
        }
        read
    }
}

/// The places in `[palette.position]` (`D103`): each one that reads is kept,
/// and each one that does not is named, so one bad place costs only itself.
/// Out of [`settings_of`] since the fold of the list of shortcuts brought
/// `[palette]` a fifth key (`D123`), under the ceiling of `D113`.
fn positions_of(item: &Item, positions: &mut Vec<(Layout, Point)>, notes: &mut Vec<SettingsNote>) {
    let Some(table) = item.as_table_like() else {
        notes.push(SettingsNote::NotATable {
            key: String::from("palette.position"),
        });
        return;
    };
    for (layout, place) in table.iter() {
        match position_of(layout, place) {
            Some(read) => positions.push(read),
            None => notes.push(SettingsNote::NotAPosition {
                key: format!("palette.position.\"{}\"", layout.escape_debug()),
            }),
        }
    }
}

/// The recent values in `[find] recent` (`UX-GUI-016`): an array whose every
/// entry reads as `pack/value`, or nothing at all - one entry that does not
/// read refuses the list rather than leaving a hole the tester cannot see. A
/// list longer than [`RECENT_KEPT`], or with an entry twice, can only be
/// written by hand, and reads as the tool would have kept it: each value once,
/// the first ones.
pub(super) fn recent_of(item: &Item) -> Option<Vec<ValueKey>> {
    let mut recent: Vec<ValueKey> = Vec::new();
    for entry in item.as_array()? {
        let key = ValueKey::parse(entry.as_str()?)?;
        if !recent.contains(&key) {
            recent.push(key);
        }
    }
    recent.truncate(RECENT_KEPT);
    Some(recent)
}

/// One remembered place: a key that reads as a layout of screens, and a table
/// holding `x` and `y` as whole numbers that fit a screen coordinate, and
/// nothing else. A third key would be dropped by the next save of the place,
/// so it is named on reading rather than lost quietly.
pub(super) fn position_of(layout: &str, place: &Item) -> Option<(Layout, Point)> {
    let layout = Layout::parse(layout)?;
    let place = place.as_table_like()?;
    if place.len() != 2 {
        return None;
    }
    let coordinate = |name| {
        place
            .get(name)
            .and_then(Item::as_integer)
            .and_then(|value| i32::try_from(value).ok())
    };
    Some((
        layout,
        Point {
            x: coordinate("x")?,
            y: coordinate("y")?,
        },
    ))
}

/// The words `palette.clearing` takes, each beside the way it names - one
/// table for reading and for writing, so the two cannot drift apart.
///
/// Public names (untouchable rule 3, `settings-format.md` 2): a word here is
/// read by every later version, so one is never renamed, only added. Text
/// rather than `true`/`false`, so that a third way - a multi-line field
/// cleared after the tester agreed (`ux-spec.md` 4) - is a new word, not a new
/// schema (`D101`).
const CLEARING_WORDS: [(Clearing, &str); 2] = [(Clearing::Line, "line"), (Clearing::Keep, "none")];

/// The way of clearing a word names, or `None` for a word that names none.
/// Exact: `Line` is not `line`, and the note says which words there are.
pub(super) fn clearing_named(word: &str) -> Option<Clearing> {
    CLEARING_WORDS
        .iter()
        .find(|(_, named)| *named == word)
        .map(|(clearing, _)| *clearing)
}

/// The word for a way of clearing.
pub(super) fn clearing_word(clearing: Clearing) -> &'static str {
    CLEARING_WORDS
        .iter()
        .find(|(way, _)| *way == clearing)
        .map_or("line", |(_, word)| word)
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use crate::settings_file::test_kit::{Scratch, full_path, key, layout, read};
    use nkb_app::{RECENT_KEPT, Settings, SettingsNote};
    use nkb_core::hotkeys::HotkeyAction;
    use nkb_core::hotkeys::HotkeyChord;
    use nkb_core::screens::Point;

    #[test]
    fn what_this_version_does_not_use_is_named_and_left_in_place() {
        let scratch = Scratch::new("notes");
        let written = concat!(
            "schema = 1\n",
            "future = true\n",
            "[palette]\n",
            "pack = \"../outside\"\n",
            "compact = \"yes\"\n",
            "compct = true\n",
        );
        scratch.write(written);
        let (settings, notes) = read(&scratch.store());
        assert_eq!(settings, Settings::default());
        assert_eq!(
            notes,
            vec![
                SettingsNote::NotAPackName {
                    key: String::from("palette.pack")
                },
                SettingsNote::NotTrueOrFalse {
                    key: String::from("palette.compact")
                },
                SettingsNote::UnknownKeys {
                    keys: vec![String::from("future"), String::from("palette.compct")]
                },
            ]
        );
        assert_eq!(scratch.text(), written, "reading changed the file");
    }

    #[test]
    fn the_team_folder_is_read_only_as_a_full_path() {
        // `D173`. The value is somebody's text: only a full path is taken, and
        // every other shape is named back and left in the file.
        let scratch = Scratch::new("team-folder");
        let written = format!("schema = 1\n[packs]\nteam-folder = '{}'\n", full_path());
        scratch.write(&written);
        let (settings, notes) = read(&scratch.store());
        assert_eq!(settings.team_folder, Some(full_path()));
        assert!(notes.is_empty(), "{notes:?}");

        for value in [
            "\"qa-packs\"",
            "\"./qa-packs\"",
            "\"\"",
            "5",
            "true",
            "[\"/a\", \"/b\"]",
            "{ path = \"/a\" }",
        ] {
            let written = format!("schema = 1\n[packs]\nteam-folder = {value}\n");
            scratch.write(&written);
            let (settings, notes) = read(&scratch.store());
            assert_eq!(settings.team_folder, None, "{value}");
            assert_eq!(
                notes,
                vec![SettingsNote::NotAFolderPath {
                    key: String::from("packs.team-folder")
                }],
                "{value}"
            );
            assert_eq!(scratch.text(), written, "reading changed the file");
        }
    }

    #[test]
    fn a_language_is_read_by_its_code_and_anything_else_is_named() {
        let scratch = Scratch::new("language");
        for (value, code) in [
            ("\"pl\"", Some("pl")),
            ("\"en\"", Some("en")),
            ("\"PL\"", None),
            ("\"Polski\"", None),
            ("\"\"", None),
            ("\"../pl\"", None),
            ("5", None),
            ("[\"pl\"]", None),
        ] {
            let written = format!("schema = 1\n[interface]\nlanguage = {value}\n");
            scratch.write(&written);
            let (settings, notes) = read(&scratch.store());
            assert_eq!(settings.language.as_deref(), code, "{value}");
            let note = SettingsNote::NotALanguage {
                key: String::from("interface.language"),
            };
            assert_eq!(notes.contains(&note), code.is_none(), "{value}: {notes:?}");
            assert_eq!(scratch.text(), written, "reading changed the file");
        }
    }

    /// `D228`: a theme or a size this version does not offer is named and left
    /// in the file, and the windows look as they usually do.
    #[test]
    fn a_theme_and_a_size_are_read_when_the_program_has_them() {
        let scratch = Scratch::new("look");
        for (line, theme, text, window) in [
            ("theme = \"sand\"", Some("sand"), None, None),
            ("theme = \"Sand\"", None, None, None),
            ("theme = 1", None, None, None),
            ("text-size = 115", None, Some(115), None),
            ("text-size = 110", None, None, None),
            ("text-size = -115", None, None, None),
            ("text-size = 65651", None, None, None),
            ("text-size = \"115\"", None, None, None),
            ("text-size = 115.0", None, None, None),
            ("window-size = 110", None, None, Some(110)),
            ("window-size = 9223372036854775807", None, None, None),
            ("window-size = [110]", None, None, None),
        ] {
            let written = format!("schema = 1\n[interface]\n{line}\n");
            scratch.write(&written);
            let (settings, notes) = read(&scratch.store());
            assert_eq!(settings.theme.as_deref(), theme, "{line}");
            assert_eq!(settings.text_size, text, "{line}");
            assert_eq!(settings.window_size, window, "{line}");
            let used = theme.is_some() || text.is_some() || window.is_some();
            assert_eq!(notes.is_empty(), used, "{line}: {notes:?}");
            assert_eq!(scratch.text(), written, "reading changed the file");
        }
    }

    /// The bar at the left edge: `true` and `false`, and anything else is named and
    /// leaves it as it usually is.
    #[test]
    fn the_bar_at_the_left_is_collapsed_by_true_and_by_nothing_else() {
        let scratch = Scratch::new("sidebar");
        for (value, collapsed) in [
            ("true", Some(true)),
            ("false", Some(false)),
            ("\"true\"", None),
            ("1", None),
            ("[]", None),
        ] {
            let written = format!("schema = 1\n[interface]\nsidebar-collapsed = {value}\n");
            scratch.write(&written);
            let (settings, notes) = read(&scratch.store());
            assert_eq!(settings.sidebar_collapsed, collapsed, "{value}");
            assert_eq!(notes.is_empty(), collapsed.is_some(), "{value}: {notes:?}");
            assert_eq!(scratch.text(), written, "reading changed the file");
        }
    }

    /// `D226`: only the word `true` is a yes.
    #[test]
    fn assistants_are_allowed_by_true_and_by_nothing_else() {
        let scratch = Scratch::new("assistants");
        for (value, allowed) in [
            ("true", Some(true)),
            ("false", Some(false)),
            ("\"true\"", None),
            ("1", None),
            ("[true]", None),
            ("{ allowed = true }", None),
        ] {
            scratch.write(&format!("schema = 1\n[assistants]\nallowed = {value}\n"));
            let (settings, notes) = read(&scratch.store());
            assert_eq!(settings.assistants, allowed, "{value}");
            assert_eq!(notes.is_empty(), allowed.is_some(), "{value}: {notes:?}");
        }
        scratch.write("schema = 1\nassistants = true\n");
        assert_eq!(read(&scratch.store()).0.assistants, None);
    }

    #[test]
    fn the_packs_table_names_what_it_does_not_know_and_a_value_where_a_table_goes() {
        let scratch = Scratch::new("packs-table");
        scratch.write("schema = 1\n[packs]\nteam-foldr = '/x'\n");
        let (settings, notes) = read(&scratch.store());
        assert_eq!(settings.team_folder, None);
        assert_eq!(
            notes,
            vec![SettingsNote::UnknownKeys {
                keys: vec![String::from("packs.team-foldr")]
            }]
        );
        scratch.write("schema = 1\npacks = '/x'\n");
        let (_, notes) = read(&scratch.store());
        assert_eq!(
            notes,
            vec![SettingsNote::NotATable {
                key: String::from("packs")
            }]
        );
    }

    #[test]
    fn the_shortcuts_table_gives_what_reads_and_names_what_does_not() {
        use nkb_app::ShortcutUnreadable;
        use nkb_core::hotkeys::ChordError;
        let scratch = Scratch::new("shortcuts");
        let written = concat!(
            "schema = 1\n",
            "[shortcuts]\n",
            "next-value = \"alt+shift+m\"\n",
            "previous-value = \"Alt+Shfit+P\"\n",
            "repeat-last = 5\n",
            "nxt-value = \"Alt+Shift+Q\"\n",
            "open-packs = \"Shift+Space\"\n",
        );
        scratch.write(written);
        let (settings, notes) = read(&scratch.store());
        let chord = |text| HotkeyChord::parse(text).expect("reads");
        // A chord that reads is given as it is, even one with a problem - that
        // question needs the other nine and belongs to `Bindings::with`.
        assert_eq!(
            settings.shortcuts,
            vec![
                (HotkeyAction::NextValue, chord("Alt+Shift+M")),
                (HotkeyAction::OpenPacks, chord("Shift+Space")),
            ]
        );
        assert_eq!(
            notes,
            vec![
                SettingsNote::NotAShortcut {
                    key: String::from("shortcuts.previous-value"),
                    why: ShortcutUnreadable::Grammar(ChordError::Unknown(String::from("Shfit"))),
                },
                SettingsNote::NotAShortcut {
                    key: String::from("shortcuts.repeat-last"),
                    why: ShortcutUnreadable::NotText,
                },
                SettingsNote::UnknownKeys {
                    keys: vec![String::from("shortcuts.nxt-value")]
                },
            ]
        );
        assert_eq!(scratch.text(), written, "reading changed the file");

        scratch.write("schema = 1\nshortcuts = \"Alt+Shift+N\"\n");
        let (settings, notes) = read(&scratch.store());
        assert!(settings.shortcuts.is_empty());
        assert_eq!(
            notes,
            vec![SettingsNote::NotATable {
                key: String::from("shortcuts")
            }]
        );
    }

    #[test]
    fn a_place_that_does_not_read_is_named_and_the_others_are_used() {
        let scratch = Scratch::new("position-bad");
        scratch.write(concat!(
            "schema = 1\n",
            "[palette.position]\n",
            "\"1920x1080@0,0\" = { x = 10, y = 20 }\n",
            "\"1920 x 1080\" = { x = 10, y = 20 }\n",
            "\"1280x720@0,0\" = { x = \"10\", y = 20 }\n",
            "\"1024x768@0,0\" = { x = 10, y = 20, z = 1 }\n",
            "\"800x600@0,0\" = { x = 99999999999, y = 20 }\n",
            "\"640x480@0,0\" = 5\n",
        ));
        let (settings, notes) = read(&scratch.store());
        assert_eq!(
            settings.positions,
            vec![(layout("1920x1080@0,0"), Point { x: 10, y: 20 })]
        );
        let named: Vec<String> = notes
            .into_iter()
            .map(|note| match note {
                SettingsNote::NotAPosition { key } => key,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            named,
            vec![
                "palette.position.\"1920 x 1080\"",
                "palette.position.\"1280x720@0,0\"",
                "palette.position.\"1024x768@0,0\"",
                "palette.position.\"800x600@0,0\"",
                "palette.position.\"640x480@0,0\"",
            ]
        );

        scratch.write("schema = 1\n[palette]\nposition = 5\n");
        assert_eq!(
            read(&scratch.store()).1,
            vec![SettingsNote::NotATable {
                key: String::from("palette.position")
            }]
        );
    }

    #[test]
    fn a_recent_list_with_one_entry_that_does_not_read_is_not_used_at_all() {
        let scratch = Scratch::new("recent-wrong");
        let store = scratch.store();
        for wrong in [
            "recent = \"whitespace/trailing-space\"",
            "recent = [\"whitespace/trailing-space\", \"whitespace\"]",
            "recent = [\"whitespace/trailing-space\", 3]",
            "recent = [\"Whitespace/trailing-space\"]",
            "recent = [\"../x/y\"]",
        ] {
            scratch.write(&format!("schema = 1\n[find]\n{wrong}\n"));
            let (settings, notes) = read(&store);
            assert_eq!(settings.recent, Vec::new(), "{wrong}");
            assert_eq!(
                notes,
                vec![SettingsNote::NotARecentList {
                    key: String::from("find.recent")
                }],
                "{wrong}"
            );
        }

        scratch.write("schema = 1\nfind = 3\n");
        assert_eq!(
            read(&store).1,
            vec![SettingsNote::NotATable {
                key: String::from("find")
            }]
        );
        scratch.write("schema = 1\n[find]\nfavourites = []\n");
        assert_eq!(
            read(&store).1,
            vec![SettingsNote::UnknownKeys {
                keys: vec![String::from("find.favourites")]
            }]
        );
    }

    /// Only a hand can write a longer list or one value twice, and it reads as
    /// the tool would have kept it.
    #[test]
    fn a_hand_written_recent_list_reads_as_the_tool_keeps_one() {
        let scratch = Scratch::new("recent-long");
        let store = scratch.store();
        let entries: Vec<String> = (0..10)
            .map(|n| format!("\"length-bombs/{n}\""))
            .chain(std::iter::once(String::from("\"length-bombs/0\"")))
            .collect();
        scratch.write(&format!(
            "schema = 1\n[find]\nrecent = [\"length-bombs/0\", {}]\n",
            entries.join(", ")
        ));
        let (settings, notes) = read(&store);
        assert_eq!(notes, Vec::new());
        assert_eq!(
            settings.recent,
            (0..RECENT_KEPT)
                .map(|n| key("length-bombs", &n.to_string()))
                .collect::<Vec<_>>(),
            "each value once, the first eight"
        );
    }
}
