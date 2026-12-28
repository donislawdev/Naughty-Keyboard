//! What nobody would type on purpose, and files nobody would write: `nkb` run
//! with command lines put together at random, `nkb` given pack files damaged at
//! random, and the settings file damaged the same way.
//!
//! # What it promises
//!
//! No input makes the program crash. Every run ends with one of the published
//! exit codes, a refusal says something on standard error, and a file the
//! program refuses to work on is left byte for byte as it was. The settings of
//! the palette are read here too, through the same store the palette uses: a
//! file it cannot use is never written over, and a change of one key leaves
//! every other setting it could read as it was.
//!
//! # The same lines on every run
//!
//! The numbers come from a small generator with a fixed seed, so a run that
//! fails here fails everywhere, and the message carries the line or the file.
//! A longer hunt is the same test with other seeds: `NKB_RANDOM_SEED=7 cargo
//! test -p nkb-cli --test random_input`.
//!
//! # Never `nkb send`
//!
//! It types into whatever window stands in front, which on a developer's
//! machine is the developer's own. The commands are a closed list without it.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use nkb_adapters::{BUILT_IN_PACKS, SettingsFile};
use nkb_app::{SettingChange, SettingsLoad, SettingsStore};

/// How many threads run the program at once. A run is a process that lives a
/// few hundredths of a second, so this is about the machine, not the test.
const WORKERS: usize = 4;

const COMMAND_LINES: usize = 400;
const DAMAGED_PACKS: usize = 120;
const DAMAGED_SETTINGS: usize = 400;

/// The seven commands that touch nothing outside the folder they run in, with
/// the switches each one takes. `boundary` stands three times because it has
/// the most of them.
const COMMANDS: &[(&str, &[&str])] = &[
    ("packs", &["--team-folder"]),
    ("show", &["--team-folder"]),
    ("emit", &["--format", "--raw", "--base64", "--team-folder"]),
    ("lint", &["--json", "--explain"]),
    ("fmt", &["--dry-run"]),
    ("new-pack", &[]),
    ("tool", &["--json", "--text", "--file"]),
    ("mcp", &["config", "codex", "allow", "deny", "status"]),
    ("boundary", BOUNDARY),
    ("boundary", BOUNDARY),
    ("boundary", BOUNDARY),
];

const BOUNDARY: &[&str] = &[
    "--max-length",
    "--unit",
    "--content",
    "--min-number",
    "--max-number",
    "--step",
    "--min-date",
    "--max-date",
    "--format",
    "--raw",
    "--base64",
];

/// Words at the edges of what an argument can be.
const WORDS: &[&str] = &[
    "",
    " ",
    "-",
    "--",
    "---",
    "=",
    "0",
    "-0",
    "1",
    "-1",
    "100000",
    "100001",
    "99999999999999999999999999",
    "1e9",
    "1e400",
    ".5",
    "5.",
    "+5",
    "1,5",
    "0.0000000000000000000000000000000000001",
    "NaN",
    "inf",
    "0x10",
    "\u{661}\u{662}",
    "\u{202E}",
    "\u{1}",
    "\u{7F}",
    "\u{FEFF}",
    "\r\n",
    "e\u{301}",
    "\u{1F468}\u{200D}\u{1F469}",
    "../..",
    "NUL",
    "a:b",
    "*",
    "%s%n",
    "'",
    "\"",
    "\\",
    "/",
    "0001-01-01",
    "9999-12-31",
    "10000-01-01",
    "2026-02-30",
    "2026-1-1",
    "json",
    "email",
    "url",
    "graphemes",
    "bytes",
    "whitespace",
    "whitespace/trailing-space",
    "WHITESPACE",
    "inspect",
    "compare",
];

/// Pieces put into a file, on top of what a pack or a settings file holds.
const PIECES: &[&[u8]] = &[
    b"\0",
    b"\xFF\xFE",
    b"\xEF\xBB\xBF",
    b"\xF0\x9F\x92",
    b"\r",
    b"\r\n",
    b"[[values]]\n",
    b"[pack]\n",
    b"[palette]\n",
    b"[",
    b"]",
    b"\"",
    b"'''",
    b"\"\"\"",
    b"\\u0000",
    b"\\uD800",
    b"= ",
    b"{a=",
    b"a.b.c = 1\n",
    b"schema = 2\n",
    b"count = 99999999999999999999\n",
    b"count = -1\n",
    b"id = 5\n",
    b"id = \"../../x\"\n",
    b"type = \"repeat\"\n",
    b"1979-05-27T07:32:00Z",
    b"nan",
    b"\x1B[31m",
    b"\xE2\x80\xAE",
    b"\n",
    b"  ",
    b"# note\n",
    b"1",
    b"key = \"x\"\n",
    b"compact = true\n",
];

/// Every key the settings file can hold, so damage has something to hit.
const SETTINGS: &str = "# written by hand\nschema = 1\n\n[palette]\npack = \"whitespace\" # mine\ncompact = false\n\
clearing = \"none\"\nshortcut-list = true\n\n[shortcuts]\nnext-value = \"Alt+Shift+M\"\n\n[welcome]\ndone = true\n\n\
[find]\nrecent = [\"whitespace/trailing-space\"]\n\n[a-later-version]\nkey = 1\n";

// ---- numbers -----------------------------------------------------------------

/// SplitMix64: a few lines, the same numbers on every machine, and no
/// dependency for them.
struct Numbers(u64);

impl Numbers {
    /// The numbers of the case `at` of one test. Each kind of input has a number of its own
    /// for `test`, so that two of them do not go through the same cases.
    fn of(test: u64, at: usize) -> Self {
        let seed = std::env::var("NKB_RANDOM_SEED")
            .ok()
            .and_then(|seed| seed.parse().ok())
            .unwrap_or(1_u64);
        Self(seed.wrapping_mul(0x1_0000_0001) ^ (test << 48) ^ at as u64)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from 0 up to `most`, `most` not included.
    fn below(&mut self, most: usize) -> usize {
        usize::try_from(self.next() % most.max(1) as u64).unwrap_or(0)
    }

    fn one_of<'a, T: ?Sized>(&mut self, all: &[&'a T]) -> &'a T {
        all[self.below(all.len())]
    }
}

// ---- running the program -----------------------------------------------------

fn nkb<S: AsRef<std::ffi::OsStr>>(args: &[S], folder: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nkb"))
        .args(args)
        .current_dir(folder)
        // `nkb mcp allow` writes the settings of whoever runs it.
        .envs(["APPDATA", "HOME", "XDG_CONFIG_HOME"].map(|place| (place, folder)))
        .stdin(Stdio::null())
        .output()
        .expect("the program this test run built starts")
}

/// What is wrong with how a run ended, or `None` when it ended the way the
/// program promises.
fn wrong_end(code: Option<i32>, stderr: &[u8]) -> Option<String> {
    let said = String::from_utf8_lossy(stderr);
    match code {
        None => Some("was stopped by the system".to_owned()),
        Some(code) if !(0..=5).contains(&code) => {
            Some(format!("ended with code {code}, which is not published"))
        }
        _ if said.contains("panicked") => Some(format!("panicked: {said}")),
        Some(2..=5) if said.trim().is_empty() => Some("refused and said nothing".to_owned()),
        _ => None,
    }
}

/// Calls `case` with every number below `cases`, on a few threads, and gives
/// back what went wrong.
fn each(cases: usize, case: impl Fn(usize) -> Vec<String> + Sync) -> Vec<String> {
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..WORKERS)
            .map(|_| {
                scope.spawn(|| {
                    let mut wrong = Vec::new();
                    loop {
                        let at = next.fetch_add(1, Ordering::Relaxed);
                        if at >= cases {
                            return wrong;
                        }
                        wrong.extend(case(at));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("no case of the test itself fails"))
            .collect()
    })
}

/// A folder of the test's own, gone when the test is.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("nkb-random-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).expect("a temporary folder");
        Self(path)
    }

    /// A folder inside it for one case, so the cases do not meet.
    fn case(&self, at: usize) -> PathBuf {
        let path = self.0.join(at.to_string());
        std::fs::create_dir_all(&path).expect("a temporary folder");
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

// ---- command lines -----------------------------------------------------------

fn command_line(numbers: &mut Numbers) -> Vec<String> {
    let (command, switches) = COMMANDS[numbers.below(COMMANDS.len())];
    let mut line = vec![command.to_owned()];
    for _ in 0..numbers.below(7) {
        let word = |numbers: &mut Numbers| match numbers.below(12) {
            0 => "9".repeat(3000),
            1 => numbers.below(200_000).to_string(),
            _ => numbers.one_of(WORDS).to_owned(),
        };
        match numbers.below(5) {
            0 | 1 if !switches.is_empty() => {
                line.push(numbers.one_of(switches).to_owned());
                line.push(word(numbers));
            }
            2 if !switches.is_empty() => {
                line.push(format!("{}={}", numbers.one_of(switches), word(numbers)));
            }
            _ => line.push(word(numbers)),
        }
    }
    line
}

#[test]
fn no_command_line_crashes_the_program() {
    let folder = Folder::new("lines");
    let wrong = each(COMMAND_LINES, |at| {
        let line = command_line(&mut Numbers::of(1, at));
        assert_ne!(line[0], "send", "this test never types into a window");
        let run = nkb(&line, &folder.case(at));
        wrong_end(run.status.code(), &run.stderr)
            .map(|wrong| format!("{line:?} {wrong}"))
            .into_iter()
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---- damaged files -----------------------------------------------------------

fn damaged(whole: &[u8], numbers: &mut Numbers) -> Vec<u8> {
    let mut file = whole.to_vec();
    for _ in 0..=numbers.below(3) {
        let at = numbers.below(file.len() + 1);
        match numbers.below(6) {
            0 => {
                let to = (at + 1 + numbers.below(24)).min(file.len());
                file.drain(at.min(to)..to);
            }
            1 if at < file.len() => file[at] = u8::try_from(numbers.below(256)).unwrap_or(0),
            2 if numbers.below(4) == 0 => file.truncate(at),
            3 => {
                // A line moved elsewhere: a key ends up under another table.
                let mut lines: Vec<&[u8]> = file.split(|byte| *byte == b'\n').collect();
                let moved = lines.remove(numbers.below(lines.len()));
                lines.insert(numbers.below(lines.len() + 1), moved);
                file = lines.join(&b'\n');
            }
            _ => {
                let piece = numbers.one_of(PIECES).to_vec();
                file.splice(at..at, piece);
            }
        }
    }
    file
}

/// Everything `nkb` does with a pack file, on one damaged file.
fn pack_case(folder: &Path, id: &str, file: &[u8]) -> Vec<String> {
    let path = folder.join(format!("{id}.toml"));
    std::fs::write(&path, file).expect("the damaged pack is written");
    let (named, inside) = (path.to_string_lossy(), folder.to_string_lossy());
    let runs: [&[&str]; 6] = [
        &["lint", &named],
        &["lint", &named, "--json"],
        &["tool", "inspect", "--file", &named],
        &["show", id, "--team-folder", &inside],
        &["emit", id, "--team-folder", &inside],
        &["fmt", &named],
    ];
    let mut wrong = Vec::new();
    let mut last = None;
    for args in runs {
        let run = nkb(args, folder);
        last = run.status.code();
        if let Some(what) = wrong_end(last, &run.stderr) {
            wrong.push(format!("{} {what}", args[0]));
        }
    }
    let after = std::fs::read(&path).expect("the pack is still there");
    if last != Some(0) && after != file {
        wrong.push("fmt refused the file and changed it".to_owned());
    }
    let left = std::fs::read_dir(folder).map_or(0, Iterator::count);
    if left != 1 {
        wrong.push(format!(
            "{left} files are in the folder, not the pack alone"
        ));
    }
    wrong
}

#[test]
fn no_damaged_pack_crashes_the_program_or_is_changed_when_refused() {
    let folder = Folder::new("packs");
    let wrong = each(DAMAGED_PACKS, |at| {
        let mut numbers = Numbers::of(2, at);
        let (id, whole) = BUILT_IN_PACKS[numbers.below(BUILT_IN_PACKS.len())];
        let file = damaged(whole.as_bytes(), &mut numbers);
        pack_case(&folder.case(at), id, &file)
            .into_iter()
            .map(|wrong| format!("{id}, case {at}: {wrong}"))
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The settings file `file`, read and then given one change, as the palette
/// does it.
fn settings_case(path: &Path, file: &[u8]) -> Result<(), String> {
    std::fs::write(path, file).expect("the damaged settings are written");
    let store = SettingsFile::at(path);
    let before = store.load();
    let still = |when: &str| {
        let now = std::fs::read(path).expect("the settings file is still there");
        (now == file)
            .then_some(())
            .ok_or_else(|| format!("{when} changed the file"))
    };
    still("reading")?;
    let SettingsLoad::Read { settings, .. } = before else {
        return match store.save(&SettingChange::Compact(true)) {
            Ok(()) => Err("a file that cannot be used took a change".to_owned()),
            Err(_) => still("a refused change"),
        };
    };
    let mut wanted = settings;
    let compact = !wanted.compact.unwrap_or(false);
    wanted.compact = Some(compact);
    if store.save(&SettingChange::Compact(compact)).is_err() {
        return still("a refused change");
    }
    match store.load() {
        SettingsLoad::Read { settings, .. } if settings == wanted => Ok(()),
        other => Err(format!(
            "after a change of one key the settings read {other:?}, not {wanted:?}"
        )),
    }
}

#[test]
fn no_damaged_settings_file_is_written_over_or_loses_a_setting() {
    let folder = Folder::new("settings");
    let wrong = each(DAMAGED_SETTINGS, |at| {
        let file = damaged(SETTINGS.as_bytes(), &mut Numbers::of(3, at));
        let path = folder.case(at).join("settings.toml");
        settings_case(&path, &file)
            .err()
            .map(|wrong| {
                format!(
                    "case {at}: {wrong}\n{}",
                    String::from_utf8_lossy(&file).escape_debug()
                )
            })
            .into_iter()
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---- the test itself ---------------------------------------------------------

/// What the checks above would say of a program that breaks the promise. A
/// check nobody saw fail cannot be told from one that never does.
#[test]
fn a_crash_and_a_silent_refusal_are_seen() {
    assert_eq!(wrong_end(Some(0), b""), None);
    assert_eq!(wrong_end(Some(1), b""), None, "a verdict may be on stdout");
    assert_eq!(wrong_end(Some(2), b"error: unknown command"), None);
    for (code, stderr) in [
        (None, &b""[..]),
        (Some(101), b"thread 'main' panicked at x.rs"),
        (Some(-1_073_741_819), b""),
        (Some(1), b"thread 'nkb-worker' panicked at y.rs"),
        (Some(2), b" \n"),
    ] {
        assert!(wrong_end(code, stderr).is_some(), "{code:?} {stderr:?}");
    }
}

/// Damage has to leave files of every kind behind: ones the program still
/// takes and ones it refuses, or the checks above only ever see one road.
#[test]
fn the_damage_leaves_some_files_that_still_read_and_some_that_do_not() {
    let folder = Folder::new("kinds");
    let path = folder.0.join("settings.toml");
    let read = (0..200)
        .filter(|at| {
            let file = damaged(SETTINGS.as_bytes(), &mut Numbers::of(3, *at));
            std::fs::write(&path, file).expect("the damaged settings are written");
            matches!(SettingsFile::at(&path).load(), SettingsLoad::Read { .. })
        })
        .count();
    assert!((20..180).contains(&read), "{read} of 200 files still read");
}
