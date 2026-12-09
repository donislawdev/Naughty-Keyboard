//! The packs of a folder the tester imported (`D209` pkt 6): the copy the
//! extension keeps of it, made from the files the browser hands over, and the
//! catalogue the copy makes with the built-in packs.
//!
//! # Why a copy
//!
//! A page of the browser is handed a folder's files once, when the tester
//! picks the folder, and cannot look at the folder again. So the extension
//! keeps what it was handed, as text this module writes and reads, and reads
//! packs from it as the program reads the tester's own folder
//! ([`FolderCopy`]). To take in a change to the files, the tester imports the
//! folder again.
//!
//! # The rules of a folder on a disk
//!
//! Only the folder itself is read, no folder below it, and its files by the
//! rule `nkb` and the palette read a pack folder with ([`kind_of_name`]): a
//! pack file is named after its pack, a translation and a hidden file are
//! passed over, any other `.toml` is named back. A folder with more than
//! [`FOLDER_FILES_LIMIT`] such files is not read, and a file larger than
//! [`PACK_FILE_LIMIT`] is listed as one that cannot be read, without being
//! read. Which files those are is decided here, from their names and sizes,
//! before the panel reads a byte of any ([`plan`]).
//!
//! # And two of its own
//!
//! The copy lives in the browser's storage beside the settings, so the pack
//! files of one import hold at most [`IMPORT_LIMIT`] bytes together - the
//! most one pack file may hold. A larger folder is refused whole: a copy of
//! part of a folder would be a list that looks complete and is not.
//!
//! A folder with no pack file in it is refused too, and the copy kept before
//! stays: picking the wrong folder must not take the tester's packs away.
//! Only "Forget these packs" does.

use nkb_adapters::pack_folder::{FOLDER_FILES_LIMIT, Kind, kind_of_name};
use nkb_adapters::{FolderCatalogue, FolderCopy};
use nkb_app::{PACK_FILE_LIMIT, SourceError};
use nkb_core::calendar::Day;
use std::cell::RefCell;
use std::rc::Rc;

use crate::state::{Writer, records};

/// The most bytes the pack files of one import may hold together: the most
/// one pack file may hold, about forty times the packs the extension carries.
pub const IMPORT_LIMIT: u64 = PACK_FILE_LIMIT;

const PACKS: &str = "nkb-packs 1";

/// The length a script gives for a file the browser would not read.
pub const UNREAD: u32 = u32::MAX;

/// The copy of an imported folder, as the extension keeps it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Imported {
    /// The folder's name, as the browser gave it.
    pub folder: String,
    /// The day it was imported, counted from 1970-01-01.
    pub day: i64,
    pub copy: FolderCopy,
}

impl Imported {
    /// The copy `text` holds, or none for a text of another form or none.
    pub fn read(text: &str) -> Option<Self> {
        if !text.starts_with(PACKS) {
            return None;
        }
        let mut imported = Self::default();
        let mut packs = Vec::new();
        let mut misnamed = Vec::new();
        for record in records(text, PACKS) {
            let fields: Vec<&str> = record.iter().map(String::as_str).collect();
            match fields.as_slice() {
                ["folder", name] => imported.folder = (*name).to_owned(),
                ["day", day] => imported.day = day.parse().unwrap_or_default(),
                ["pack", id, text] => packs.push(((*id).to_owned(), Ok((*text).to_owned()))),
                ["unreadable", id, why] => {
                    packs.push(((*id).to_owned(), Err(error_of(why))));
                }
                ["misnamed", name] => misnamed.push((*name).to_owned()),
                _ => {}
            }
        }
        imported.copy = FolderCopy::new(packs, misnamed);
        Some(imported)
    }

    pub fn write(&self) -> String {
        let mut out = Writer::new(PACKS);
        out.record(&["folder", &self.folder]);
        out.record(&["day", &self.day.to_string()]);
        for (id, text) in self.copy.packs() {
            match text {
                Ok(text) => out.record(&["pack", id, text]),
                Err(why) => out.record(&["unreadable", id, word_of(*why)]),
            }
        }
        for name in self.copy.misnamed() {
            out.record(&["misnamed", name]);
        }
        out.done()
    }
}

const fn word_of(error: SourceError) -> &'static str {
    match error {
        SourceError::NotFound => "not-found",
        SourceError::Unreadable => "unreadable",
        SourceError::NotUtf8 => "not-utf-8",
        SourceError::TooLarge => "too-large",
    }
}

fn error_of(word: &str) -> SourceError {
    [
        SourceError::NotFound,
        SourceError::NotUtf8,
        SourceError::TooLarge,
    ]
    .into_iter()
    .find(|error| word_of(*error) == word)
    .unwrap_or(SourceError::Unreadable)
}

/// The packs a press, the panel and "Find a value" read from: the built-in
/// packs and the copy the extension keeps, as the tester's own folder.
///
/// Two of them are the same packs when they were read from the same text,
/// which [`Packs::same`] tells without comparing any pack.
#[derive(Debug, Clone)]
pub struct Packs(Rc<Read>);

#[derive(Debug)]
struct Read {
    catalogue: FolderCatalogue,
    /// What the pack folder window says of the copy: none for no copy.
    about: Option<About>,
}

/// The copy, as the pack folder window names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About {
    pub folder: String,
    pub day: i64,
    /// Every pack file of the copy by its identifier, those that cannot be
    /// read too, in the order of the identifiers.
    pub packs: Vec<String>,
    /// The `.toml` files whose name is not a pack name, as the browser gave
    /// the name.
    pub misnamed: Vec<String>,
}

thread_local! {
    /// The text of the copy read last, and what it read as. The panel draws
    /// itself, and "Find a value" answers each key, from the texts the
    /// extension keeps, and the copy is the same text every time until the
    /// next import - up to [`IMPORT_LIMIT`] of it, unescaped and sorted.
    static READ: RefCell<Option<(String, Packs)>> = const { RefCell::new(None) };
}

impl Packs {
    /// The packs with the copy `packs` keeps, the text the extension stored:
    /// the built-in packs alone for no copy.
    pub fn read(packs: &str) -> Self {
        READ.with(|read| {
            let mut read = read.borrow_mut();
            if let Some((text, kept)) = read.as_ref()
                && text == packs
            {
                return kept.clone();
            }
            let kept = Self::of(Imported::read(packs));
            *read = Some((packs.to_owned(), kept.clone()));
            kept
        })
    }

    fn of(imported: Option<Imported>) -> Self {
        let about = imported.as_ref().map(|imported| About {
            folder: imported.folder.clone(),
            day: imported.day,
            packs: imported
                .copy
                .packs()
                .iter()
                .map(|(id, _)| id.clone())
                .collect(),
            misnamed: imported.copy.misnamed().to_vec(),
        });
        let catalogue = FolderCatalogue::of_copy(imported.map(|imported| imported.copy));
        Self(Rc::new(Read { catalogue, about }))
    }

    pub fn catalogue(&self) -> &FolderCatalogue {
        &self.0.catalogue
    }

    /// The copy, as the pack folder window names it: none for no copy.
    pub fn about(&self) -> Option<&About> {
        self.0.about.as_ref()
    }

    /// Whether both were read from the same text.
    pub fn same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Why a folder was not imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// No pack file in it - nothing named `.toml` at its top.
    NoPackFiles,
    /// More pack files than [`FOLDER_FILES_LIMIT`].
    TooManyFiles,
    /// Pack files holding more than [`IMPORT_LIMIT`] bytes together.
    TooLarge,
    /// What the script read is not what the names and sizes promised.
    Changed,
}

/// What a folder is, from its files' names and sizes, before any is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// The folder's name, as the browser gave it.
    pub folder: String,
    /// Each pack file, by its identifier and its place in the files given,
    /// in the order of the files given. Those that may be read are in `read`.
    packs: Vec<(String, usize)>,
    /// The places of the files to read, in the order given.
    pub read: Vec<usize>,
    misnamed: Vec<String>,
}

/// The pack files of the folder the browser handed over as `paths` - each
/// file's place inside the folder, the folder's name first, as a browser
/// gives it (`webkitRelativePath`) - with their `sizes` in bytes.
///
/// # Errors
///
/// The reason the folder is not imported at all.
pub fn plan(paths: &[String], sizes: &[f64]) -> Result<Plan, (String, Refusal)> {
    let folder = paths
        .first()
        .and_then(|path| path.split('/').next())
        .unwrap_or_default()
        .to_owned();
    let mut plan = Plan {
        folder,
        packs: Vec::new(),
        read: Vec::new(),
        misnamed: Vec::new(),
    };
    let mut bytes: u64 = 0;
    for (at, path) in paths.iter().enumerate() {
        // Only the folder itself: a file in a folder below has a second `/`.
        let Some((_, name)) = path.split_once('/') else {
            continue;
        };
        if name.contains('/') {
            continue;
        }
        match kind_of_name(name) {
            Some(Kind::Pack(id)) => {
                let size = size_of(sizes.get(at).copied());
                if size <= PACK_FILE_LIMIT {
                    bytes = bytes.saturating_add(size);
                    plan.read.push(at);
                }
                plan.packs.push((id, at));
            }
            Some(Kind::Misnamed(name)) => plan.misnamed.push(name),
            None => {}
        }
        if plan.packs.len() + plan.misnamed.len() > FOLDER_FILES_LIMIT {
            return Err((plan.folder, Refusal::TooManyFiles));
        }
    }
    if plan.packs.is_empty() {
        return Err((plan.folder, Refusal::NoPackFiles));
    }
    if bytes > IMPORT_LIMIT {
        return Err((plan.folder, Refusal::TooLarge));
    }
    Ok(plan)
}

/// A size as a script gives it: a number, and anything that is not a size
/// counts as too large to read.
fn size_of(size: Option<f64>) -> u64 {
    match size {
        Some(size) if size.is_finite() && size >= 0.0 => size as u64,
        _ => u64::MAX,
    }
}

/// The copy of the folder `paths` and `sizes` name, from the bytes of the
/// files its [`plan`] reads: `bytes` holds them one after another, each as
/// long as `lengths` says, in the order of `plan.read`, and a file the
/// browser would not read has the length [`UNREAD`] and no bytes.
///
/// # Errors
///
/// The reason the folder is not imported at all.
pub fn copy(
    paths: &[String],
    sizes: &[f64],
    bytes: &[u8],
    lengths: &[u32],
    today: Day,
) -> Result<Imported, (String, Refusal)> {
    let Plan {
        folder,
        packs,
        read,
        misnamed,
    } = plan(paths, sizes)?;
    if lengths.len() != read.len() {
        return Err((folder, Refusal::Changed));
    }
    let mut read = read.into_iter().zip(lengths.iter().copied()).peekable();
    let mut texts = Vec::with_capacity(packs.len());
    let mut rest = bytes;
    let mut total: u64 = 0;
    for (id, at) in packs {
        // A pack file the plan did not read was too large to.
        let Some((_, length)) = read.next_if(|(place, _)| *place == at) else {
            texts.push((id, Err(SourceError::TooLarge)));
            continue;
        };
        if length == UNREAD {
            texts.push((id, Err(SourceError::Unreadable)));
            continue;
        }
        let Some((file, after)) = rest.split_at_checked(length as usize) else {
            return Err((folder, Refusal::Changed));
        };
        rest = after;
        total = total.saturating_add(file.len() as u64);
        let text = if file.len() as u64 > PACK_FILE_LIMIT {
            Err(SourceError::TooLarge)
        } else {
            String::from_utf8(file.to_vec()).map_err(|_| SourceError::NotUtf8)
        };
        texts.push((id, text));
    }
    if !rest.is_empty() {
        return Err((folder, Refusal::Changed));
    }
    if total > IMPORT_LIMIT {
        return Err((folder, Refusal::TooLarge));
    }
    Ok(Imported {
        folder,
        day: today.days_since_1970(),
        copy: FolderCopy::new(texts, misnamed),
    })
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_app::{PackCatalogue, PackSource};

    const TODAY: Day = Day::from_days_since_1970(20_796);

    fn paths(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| format!("mine/{name}")).collect()
    }

    #[test]
    fn only_the_folder_itself_is_read_by_the_rule_of_a_pack_folder() {
        let names = paths(&[
            "alpha.toml",
            "sub/beta.toml",
            "alpha.pl.toml",
            ".hidden.toml",
            "My Pack.toml",
            "notes.txt",
            "gamma.toml",
        ]);
        let plan = plan(&names, &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]).expect("a plan");
        assert_eq!(plan.folder, "mine");
        assert_eq!(plan.read, [0, 6]);
        assert_eq!(plan.misnamed, ["My Pack.toml"]);
    }

    #[test]
    fn a_folder_is_refused_whole_when_it_is_not_a_pack_folder() {
        let none = plan(&paths(&["notes.txt", "sub/alpha.toml"]), &[1.0, 1.0]);
        assert_eq!(none, Err(("mine".to_owned(), Refusal::NoPackFiles)));
        // A name that is not a pack name is not a pack file either.
        let misnamed = plan(&paths(&["My Pack.toml"]), &[1.0]);
        assert_eq!(misnamed, Err(("mine".to_owned(), Refusal::NoPackFiles)));
        assert_eq!(plan(&[], &[]), Err((String::new(), Refusal::NoPackFiles)));

        let many: Vec<String> = (0..=FOLDER_FILES_LIMIT)
            .map(|at| format!("mine/pack-{at}.toml"))
            .collect();
        let sizes = vec![1.0; many.len()];
        assert_eq!(
            plan(&many, &sizes),
            Err(("mine".to_owned(), Refusal::TooManyFiles))
        );
        assert!(plan(&many[1..], &sizes[1..]).is_ok(), "at the limit");

        let half = (IMPORT_LIMIT / 2 + 1) as f64;
        assert_eq!(
            plan(&paths(&["alpha.toml", "beta.toml"]), &[half, half]),
            Err(("mine".to_owned(), Refusal::TooLarge))
        );
    }

    #[test]
    fn a_file_too_large_is_listed_unread_and_the_rest_imported() {
        let names = paths(&["alpha.toml", "huge.toml", "beta.toml"]);
        let sizes = [5.0, (PACK_FILE_LIMIT + 1) as f64, 4.0];
        let planned = plan(&names, &sizes).expect("a plan");
        assert_eq!(planned.read, [0, 2]);
        let imported = copy(&names, &sizes, b"alphabeta", &[5, 4], TODAY).expect("imported");
        assert_eq!(
            imported.copy.packs(),
            [
                ("alpha".to_owned(), Ok("alpha".to_owned())),
                ("beta".to_owned(), Ok("beta".to_owned())),
                ("huge".to_owned(), Err(SourceError::TooLarge)),
            ]
        );
        assert_eq!(imported.day, 20_796);
    }

    #[test]
    fn a_file_the_browser_would_not_read_or_not_text_is_named_as_such() {
        let names = paths(&["alpha.toml", "beta.toml"]);
        let imported =
            copy(&names, &[1.0, 2.0], &[0xff, 0xfe], &[UNREAD, 2], TODAY).expect("imported");
        assert_eq!(
            imported.copy.packs(),
            [
                ("alpha".to_owned(), Err(SourceError::Unreadable)),
                ("beta".to_owned(), Err(SourceError::NotUtf8)),
            ]
        );
    }

    #[test]
    fn bytes_that_do_not_match_the_plan_import_nothing() {
        let names = paths(&["alpha.toml", "beta.toml"]);
        let refused = Err(("mine".to_owned(), Refusal::Changed));
        assert_eq!(copy(&names, &[1.0, 1.0], b"ab", &[1], TODAY), refused);
        assert_eq!(copy(&names, &[1.0, 1.0], b"a", &[1, 1], TODAY), refused);
        assert_eq!(copy(&names, &[1.0, 1.0], b"abc", &[1, 1], TODAY), refused);
    }

    #[test]
    fn the_copy_comes_back_as_it_was_written_and_reads_as_the_own_folder() {
        let names = paths(&["whitespace.toml", "mine.toml", "Not Mine.toml"]);
        let text = "a\tb\nc\\d\r\n";
        let bytes = format!("{text}x");
        let imported =
            copy(&names, &[9.0, 1.0, 1.0], bytes.as_bytes(), &[9, 1], TODAY).expect("imported");
        let written = imported.write();
        assert_eq!(Imported::read(&written), Some(imported));
        assert_eq!(Imported::read("nkb-settings 1\n"), None);

        let packs = Packs::read(&written);
        let catalogue = packs.catalogue();
        assert_eq!(catalogue.read("whitespace"), Ok(text.to_owned()));
        assert_eq!(catalogue.read("mine"), Ok("x".to_owned()));
        // No copy: the built-in packs alone.
        let none = Packs::read("");
        assert_ne!(none.catalogue().read("whitespace"), Ok(text.to_owned()));
        assert!(none.catalogue().find("mine").is_none());
        assert!(Packs::read(&written).same(&Packs::read(&written)));
        assert!(!none.same(&Packs::read(&written)));
    }
}
