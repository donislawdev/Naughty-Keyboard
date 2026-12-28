//! The words of the extension's pack folder window, where the tester imports a
//! folder of their own packs (`D209`): what the window shows of the copy the
//! extension keeps, and what came of each click.
//!
//! A folder's name and a pack's identifier come from the tester's disk, so
//! they go out escaped and cut, as the page's own text does ([`page_text`]).
//! The lines of `nkb lint` beside a pack are its own words ([`crate::lint_text`]).

use super::page_text;
use crate::i18n::fill;
use crate::i18n::packs::{PacksLabel, pattern_packs_label};
use crate::language::said;

/// The fixed words of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportLabel {
    /// The window's heading.
    Heading,
    /// Where the packs come from and which one wins, in one sentence.
    Summary,
    /// The link in the heading of "Find a value" that opens the window.
    Link,
    LinkAction,
    /// The window's main action: the browser's folder picker.
    Import,
    ImportAction,
    /// Takes the copy away.
    Forget,
    ForgetAction,
    Close,
    CloseAction,
    /// The state line while no folder is imported.
    NoFolder,
    /// Where the copy comes from: the folder's name and the day.
    From,
    /// The heading of the list of packs with something to say.
    Problems,
    /// A browser may ask before it hands over a folder's files.
    BrowserAsks,
    /// After the lines of a pack the window shows: how many it does not.
    More,
}

/// What a pack of the copy has to say, beside its lines of `nkb lint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackNote {
    /// It has errors, so it does not load: the words of "Find a value".
    Refused,
    /// It loads, and `nkb lint` warns about it.
    Warnings,
    /// The browser could not read the file.
    Unread,
    /// The file was larger than a pack file may be, and was not read.
    TooLarge,
}

/// What came of a click in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportNews {
    /// A folder is imported, and its packs are offered.
    Imported,
    /// The folder held no pack file at all.
    NoPackFiles,
    /// The folder held more pack files than a pack folder may.
    TooManyFiles,
    /// Its pack files hold more than the extension keeps.
    TooLarge,
    /// The files changed between the look at their names and the reading.
    Changed,
    /// The browser would not keep the copy.
    NotKept,
    /// The copy is gone, and with it its packs.
    Forgotten,
    /// The browser would not take the copy away.
    NotForgotten,
}

fn pattern_import_label(label: ImportLabel) -> &'static str {
    said!(match label {
        ImportLabel::Heading => "Pack folder",
        ImportLabel::Summary => {
            "Packs from a folder you import are offered beside the extension's own. A pack named like one of the extension's is used instead of it. After you change the files, import the folder again."
        }
        ImportLabel::Link => "Pack folder",
        ImportLabel::LinkAction => "Open the pack folder window",
        ImportLabel::Import => "Import a folder",
        ImportLabel::ImportAction => "Choose a folder of packs to import",
        ImportLabel::Forget => "Forget these packs",
        ImportLabel::ForgetAction => "Forget the imported packs",
        ImportLabel::Close => "Close",
        ImportLabel::CloseAction => "Close the pack folder window",
        ImportLabel::NoFolder => {
            "No folder is imported, so only the extension's own packs are offered."
        }
        ImportLabel::From => "From the folder \"{folder}\", imported {day}.",
        ImportLabel::Problems => "What nkb lint says",
        ImportLabel::More => "and {count} more - nkb lint on the file lists them all",
        ImportLabel::BrowserAsks => {
            "Your browser then asks whether to upload the folder's files to this site. Here the site is the extension: it reads only the pack files and keeps a copy of them in its own storage. Nothing goes to the page or leaves the browser."
        }
    })
}

fn pattern_pack_note(note: PackNote) -> &'static str {
    said!(match note {
        PackNote::Refused => pattern_packs_label(PacksLabel::Refused),
        PackNote::Warnings => "{id}, loads with warnings",
        PackNote::Unread => "{id}, the browser could not read the file. Import the folder again.",
        PackNote::TooLarge => {
            "{id}, larger than {limit}, the most a pack file may hold, so it was not read."
        }
    })
}

fn pattern_import_news(news: ImportNews) -> &'static str {
    said!(match news {
        ImportNews::Imported => "The packs of \"{folder}\" are imported and offered now.",
        ImportNews::NoPackFiles => {
            "\"{folder}\" holds no pack file, so nothing was imported. A pack file is named after its pack, such as whitespace.toml."
        }
        ImportNews::TooManyFiles => {
            "\"{folder}\" holds more than {limit} pack files, so nothing was imported. Is it the right folder?"
        }
        ImportNews::TooLarge => {
            "The pack files of \"{folder}\" hold more than {limit} together, the most the extension keeps, so nothing was imported."
        }
        ImportNews::Changed => {
            "The files of \"{folder}\" changed while they were read, so nothing was imported. Import the folder again."
        }
        ImportNews::NotKept => "The packs could not be kept, so nothing was imported: {reason}",
        ImportNews::NotForgotten => "The imported packs could not be forgotten: {reason}",
        ImportNews::Forgotten => {
            "The imported packs are forgotten. Only the extension's own packs are offered."
        }
    })
}

/// A fixed word of the window.
#[must_use]
pub fn import_label(label: ImportLabel) -> &'static str {
    pattern_import_label(label)
}

/// The line that says where the copy comes from: the folder's name, as the
/// browser gave it, and the day it was imported.
#[must_use]
pub fn folder_from(folder: &str, day: &str) -> String {
    fill(
        pattern_import_label(ImportLabel::From),
        &[("folder", &page_text(folder)), ("day", day)],
    )
}

/// The line of a pack of the copy that has something to say.
#[must_use]
pub fn pack_note(note: PackNote, id: &str, limit: &str) -> String {
    fill(
        pattern_pack_note(note),
        &[("id", &page_text(id)), ("limit", limit)],
    )
}

/// The line after the `shown` lines of `nkb lint` of a pack that has `count`
/// more.
#[must_use]
pub fn more_lines(count: usize) -> String {
    fill(
        pattern_import_label(ImportLabel::More),
        &[("count", &count.to_string())],
    )
}

/// What came of a click: `folder` is the folder's name as the browser gave
/// it, `limit` the limit the sentence names, and `reason` the browser's own
/// words.
#[must_use]
pub fn import_news(news: ImportNews, folder: &str, limit: &str, reason: &str) -> String {
    fill(
        pattern_import_news(news),
        &[
            ("folder", &page_text(folder)),
            ("limit", limit),
            ("reason", &page_text(reason)),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_name_from_the_disk_is_escaped_in_every_sentence() {
        let folder = "packs\u{202E}txt";
        let said = import_news(ImportNews::Imported, folder, "", "");
        assert!(said.contains("packs\\u202Etxt"), "{said}");
        assert!(!said.contains('\u{202E}'));
        assert!(folder_from(folder, "2026-12-09").contains("packs\\u202Etxt"));
    }

    #[test]
    fn every_sentence_fills_every_place_it_names() {
        let news = [
            ImportNews::Imported,
            ImportNews::NoPackFiles,
            ImportNews::TooManyFiles,
            ImportNews::TooLarge,
            ImportNews::Changed,
            ImportNews::NotKept,
            ImportNews::Forgotten,
            ImportNews::NotForgotten,
        ];
        for each in news {
            let said = import_news(each, "mine", "4 MiB", "quota");
            assert!(!said.contains('{'), "{said}");
        }
        assert!(!more_lines(3).contains('{'));
        let notes = [
            PackNote::Refused,
            PackNote::Warnings,
            PackNote::Unread,
            PackNote::TooLarge,
        ];
        for note in notes {
            assert!(!pack_note(note, "mine", "4 MiB").contains('{'));
        }
        assert!(!folder_from("mine", "2026-12-09").contains('{'));
    }
}
