//! The panel's pack folder window (`D209` pkt 6), opened from "Find a value"
//! as the program's is from its value window: which folder the packs of the
//! tester come from, what `nkb lint` says of each of them, and what came of
//! an import.
//!
//! The lines are the lines `nkb lint` prints, in its words, because a pack
//! that does not load in the browser does not load in the program either,
//! and the tester fixes it with the same rule in hand.

use std::cell::RefCell;

use nkb_adapters::TomlPackFormat;
use nkb_adapters::i18n::browser::{
    ImportLabel, ImportNews, PackNote, folder_from, import_label, import_news, more_lines,
    pack_note,
};
use nkb_adapters::i18n::{folder_state, misnamed_note};
use nkb_adapters::lint_text;
use nkb_adapters::pack_folder::FOLDER_FILES_LIMIT;
use nkb_app::{CatalogueSource, LintOutcome, PackCatalogue, SourceError, lint_pack};
use nkb_core::calendar::Day;

use crate::imported::{self, IMPORT_LIMIT, Packs, Refusal};
use crate::json;
use crate::press::held;
use crate::state::{Session, Settings};

/// The most lines of `nkb lint` the window shows of one pack. A pack with
/// more says how many more: the window is there to say which pack to open,
/// and `nkb lint` lists the rest.
const LINES_SHOWN: usize = 12;

/// The most characters of one line. A line quotes names from the file, and
/// a name in a pack from a stranger can be as long as the file.
const LINE_SHOWN: usize = 300;

/// What the window says of one pack of the copy.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Told {
    title: String,
    /// It does not load, or cannot be read.
    fault: bool,
    lines: Vec<String>,
}

thread_local! {
    /// What the window said of the packs read last. `nkb lint` reads every
    /// pack of the copy, and the panel draws the window again at every change
    /// of what the extension keeps, while the copy stays the same.
    static TOLD: RefCell<Option<(Packs, Vec<Told>)>> = const { RefCell::new(None) };
}

/// The window as JSON for its view: the copy `packs` describes, with no news.
pub fn model(packs: &Packs) -> String {
    let about = packs.about();
    let from = about.map_or_else(
        || import_label(ImportLabel::NoFolder).to_owned(),
        |about| folder_from(&about.folder, &day_text(about.day)),
    );
    let state = about
        .and_then(|_| packs.catalogue().holds_of(CatalogueSource::Own))
        .map(|holds| folder_state(CatalogueSource::Own, holds));
    let misnamed = about.and_then(|about| {
        let names: Vec<&str> = about.misnamed.iter().map(String::as_str).collect();
        misnamed_note(CatalogueSource::Own, &names)
    });
    let told = told(packs).into_iter().map(|told| {
        json::Object::new()
            .text("title", &told.title)
            .flag("fault", told.fault)
            .raw("lines", &json::texts(&told.lines))
            .close()
    });
    json::Object::new()
        .text("heading", import_label(ImportLabel::Heading))
        .text("summary", import_label(ImportLabel::Summary))
        .text("close", import_label(ImportLabel::Close))
        .text("closeAction", import_label(ImportLabel::CloseAction))
        .text("import", import_label(ImportLabel::Import))
        .text("importAction", import_label(ImportLabel::ImportAction))
        .text_if("forget", about.map(|_| import_label(ImportLabel::Forget)))
        .text("forgetAction", import_label(ImportLabel::ForgetAction))
        .text("asks", import_label(ImportLabel::BrowserAsks))
        .text("from", &from)
        .text_if("state", state.as_ref().map(|(text, _)| text.as_str()))
        .text_if("misnamed", misnamed.as_deref())
        .text("problems", import_label(ImportLabel::Problems))
        .raw("packs", &json::array(told))
        .close()
}

fn day_text(day: i64) -> String {
    let (year, month, day) = Day::from_days_since_1970(day).civil();
    format!("{year:04}-{month:02}-{day:02}")
}

/// What the window says of each pack of the copy that has something to say,
/// in the order of the identifiers.
fn told(packs: &Packs) -> Vec<Told> {
    TOLD.with(|kept| {
        let mut kept = kept.borrow_mut();
        if let Some((read, told)) = kept.as_ref()
            && read.same(packs)
        {
            return told.clone();
        }
        let told: Vec<Told> = packs
            .about()
            .map(|about| {
                about
                    .packs
                    .iter()
                    .filter_map(|id| told_of(packs, &about.folder, id))
                    .collect()
            })
            .unwrap_or_default();
        *kept = Some((packs.clone(), told.clone()));
        told
    })
}

fn told_of(packs: &Packs, folder: &str, id: &str) -> Option<Told> {
    let unread = |note: PackNote| Told {
        title: pack_note(note, id, &lint_text::pack_file_limit()),
        fault: true,
        lines: Vec::new(),
    };
    let report = match lint_pack(packs.catalogue(), &TomlPackFormat, id) {
        LintOutcome::Judged(report) => report,
        LintOutcome::TooLarge => return Some(unread(PackNote::TooLarge)),
        LintOutcome::NotFound | LintOutcome::Unreadable => return Some(unread(PackNote::Unread)),
    };
    if report.problems.is_empty() {
        return None;
    }
    let fault = report.errors() > 0;
    let note = if fault {
        PackNote::Refused
    } else {
        PackNote::Warnings
    };
    let all = lint_text::lines(&report, &format!("{folder}/{id}.toml"));
    let mut lines: Vec<String> = all.iter().take(LINES_SHOWN).map(|line| cut(line)).collect();
    if all.len() > LINES_SHOWN {
        lines.push(more_lines(all.len() - LINES_SHOWN));
    }
    Some(Told {
        title: pack_note(note, id, ""),
        fault,
        lines,
    })
}

/// A line of `nkb lint`, which escapes what it quotes, cut after
/// [`LINE_SHOWN`] characters.
fn cut(line: &str) -> String {
    match line.char_indices().nth(LINE_SHOWN) {
        None => line.to_owned(),
        Some((at, _)) => format!("{}\u{2026}", &line[..at]),
    }
}

/// The files of a folder to read, from their names and sizes, as JSON text:
/// `read`, their places among the files given, or the `said` and `fault` of
/// a folder that is not imported at all.
pub fn planned(paths: &[String], sizes: &[f64]) -> String {
    match imported::plan(paths, sizes) {
        Ok(plan) => json::Object::new()
            .raw(
                "read",
                &json::array(plan.read.iter().map(ToString::to_string)),
            )
            .close(),
        Err((folder, refusal)) => refused(&folder, &refusal),
    }
}

/// The copy of a folder from the bytes of the files its plan reads, as JSON
/// text: `packs`, the text to keep, or what [`planned`] gives of a refusal.
pub fn copied(
    paths: &[String],
    sizes: &[f64],
    bytes: &[u8],
    lengths: &[u32],
    today: Day,
) -> String {
    match imported::copy(paths, sizes, bytes, lengths, today) {
        Ok(imported) => json::Object::new()
            .text("packs", &imported.write())
            .text("folder", &imported.folder)
            .close(),
        Err((folder, refusal)) => refused(&folder, &refusal),
    }
}

fn refused(folder: &str, refusal: &Refusal) -> String {
    let (news, limit) = match refusal {
        Refusal::NoPackFiles => (ImportNews::NoPackFiles, String::new()),
        Refusal::TooManyFiles => (ImportNews::TooManyFiles, FOLDER_FILES_LIMIT.to_string()),
        Refusal::TooLarge => (
            ImportNews::TooLarge,
            format!("{} MiB", IMPORT_LIMIT / (1024 * 1024)),
        ),
        Refusal::Changed => (ImportNews::Changed, String::new()),
    };
    said(&import_news(news, folder, &limit, ""), true)
}

fn said(text: &str, fault: bool) -> String {
    json::Object::new()
        .text("said", text)
        .flag("fault", fault)
        .close()
}

/// What came of a change of the copy, by its word - `imported`, `not-kept`,
/// `forgotten` or `not-forgotten` - as JSON text with `said` and `fault`:
/// `folder` is the folder's name, and `reason` the browser's words where it
/// did not keep the copy or take it away.
pub fn news(word: &str, folder: &str, reason: &str) -> String {
    let (news, fault) = match word {
        "imported" => (ImportNews::Imported, false),
        "forgotten" => (ImportNews::Forgotten, false),
        "not-forgotten" => (ImportNews::NotForgotten, true),
        _ => (ImportNews::NotKept, true),
    };
    said(&import_news(news, folder, "", reason), fault)
}

/// The session a change of the copy from `before` to `after` leaves.
///
/// Where the pack in use, or the pack the value that went out last came
/// from, reads otherwise after the change - edited, gone, or there only now -
/// the session starts over: the place it keeps is a place in the pack as it
/// was, and the report block cites a value of it. Otherwise it stays.
pub fn session_after(
    settings: &Settings,
    session: Session,
    before: &Packs,
    after: &Packs,
    today: Day,
) -> Session {
    let in_use = held(settings, before.catalogue(), session.place.as_ref(), today)
        .filter(|held| held.made.is_none())
        .map(|held| held.pack);
    let last = session.last.as_ref().map(|last| last.pack.clone());
    let text = |packs: &Packs, id: &str| -> Option<Result<String, SourceError>> {
        packs.catalogue().find(id).map(|found| found.text)
    };
    let changed = in_use
        .iter()
        .chain(last.iter())
        .any(|id| text(before, id) != text(after, id));
    if changed { Session::default() } else { session }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::imported::Imported;
    use nkb_adapters::BUILT_IN_PACKS;

    const TODAY: Day = Day::from_days_since_1970(20_796);

    /// The text of a copy of the folder `mine` holding `files`, each by its
    /// name and its text.
    fn copy_of(files: &[(&str, &str)]) -> String {
        let paths: Vec<String> = files
            .iter()
            .map(|(name, _)| format!("mine/{name}"))
            .collect();
        let sizes: Vec<f64> = files.iter().map(|(_, text)| text.len() as f64).collect();
        // The script reads the files the plan names, and only those.
        let read = imported::plan(&paths, &sizes).expect("a plan").read;
        let bytes: Vec<u8> = read.iter().flat_map(|at| files[*at].1.bytes()).collect();
        let lengths: Vec<u32> = read
            .iter()
            .map(|at| u32::try_from(files[*at].1.len()).expect("a short text"))
            .collect();
        imported::copy(&paths, &sizes, &bytes, &lengths, TODAY)
            .expect("imported")
            .write()
    }

    fn built_in(id: &str) -> &'static str {
        BUILT_IN_PACKS
            .iter()
            .find(|(pack, _)| *pack == id)
            .map(|(_, text)| *text)
            .expect("built in")
    }

    #[test]
    fn a_pack_that_does_not_load_is_told_with_the_lines_of_nkb_lint() {
        let packs = Packs::read(&copy_of(&[
            ("whitespace.toml", "[pack]\nid = \"whitespace\"\n"),
            ("encoding-mojibake.toml", built_in("encoding-mojibake")),
            ("My Pack.toml", ""),
        ]));
        let model = model(&packs);
        assert!(model.contains("whitespace, does not load"), "{model}");
        assert!(model.contains("mine/whitespace.toml"), "{model}");
        assert!(model.contains("E003"), "{model}");
        // A pack that loads with nothing to say is not listed.
        assert!(!model.contains("encoding-mojibake,"), "{model}");
        assert!(model.contains("From the folder \\\"mine\\\", imported 2026-12-09."));
        assert!(model.contains("My Pack.toml"), "{model}");
        assert!(model.contains("\"forget\""), "{model}");

        let none = model_of_none();
        assert!(!none.contains("\"forget\""), "{none}");
        assert!(none.contains("No folder is imported"), "{none}");
    }

    fn model_of_none() -> String {
        model(&Packs::read(""))
    }

    #[test]
    fn a_pack_with_many_problems_says_how_many_it_does_not_show() {
        let mut text = String::from(built_in("whitespace"));
        for at in 0..20 {
            text.push_str(&format!("\nunknown-{at} = 1"));
        }
        let packs = Packs::read(&copy_of(&[("whitespace.toml", &text)]));
        let told = told(&packs);
        let lines = &told.first().expect("told").lines;
        assert_eq!(lines.len(), LINES_SHOWN + 1, "{lines:?}");
        assert!(lines[LINES_SHOWN].starts_with("and "), "{lines:?}");
    }

    #[test]
    fn a_refused_folder_says_why_and_imports_nothing() {
        let said = planned(&["mine/notes.txt".to_owned()], &[1.0]);
        assert!(said.contains("holds no pack file"), "{said}");
        assert!(said.contains("\"fault\":true"), "{said}");
        let read = planned(
            &["mine/alpha.toml".to_owned(), "mine/beta.toml".to_owned()],
            &[1.0, 1.0],
        );
        assert_eq!(read, "{\"read\":[0,1]}");
    }

    #[test]
    fn the_session_starts_over_only_when_the_pack_it_is_in_reads_otherwise() {
        let settings = Settings {
            pack: Some("whitespace".to_owned()),
            ..Settings::default()
        };
        let session = Session {
            said: vec![crate::model::Said::plain("kept".to_owned())],
            ..Session::default()
        };
        let mine = built_in("whitespace").replacen("\"whitespace\"", "\"mine\"", 1);
        let none = Packs::read("");
        let other = Packs::read(&copy_of(&[("mine.toml", &mine)]));
        let kept = session_after(&settings, session.clone(), &none, &other, TODAY);
        assert_eq!(
            kept, session,
            "a pack beside the one in use changed nothing"
        );

        let edited = Packs::read(&copy_of(&[(
            "whitespace.toml",
            built_in("encoding-mojibake"),
        )]));
        let over = session_after(&settings, session.clone(), &none, &edited, TODAY);
        assert_eq!(over, Session::default());

        let in_mine = Settings {
            pack: Some("mine".to_owned()),
            ..Settings::default()
        };
        let back = session_after(&in_mine, session, &other, &Packs::read(""), TODAY);
        assert_eq!(
            back,
            Session::default(),
            "forgetting the copy is a change too"
        );
        assert!(Imported::read("").is_none());
    }
}
