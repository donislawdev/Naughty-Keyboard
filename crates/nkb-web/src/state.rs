//! What the extension keeps between two presses, as text this module writes
//! and reads. The extension's scripts only store it: a press, the panel and
//! the background all hand it back here unread.
//!
//! # Two texts, kept where the program keeps the same things
//!
//! The program remembers the pack it was on, and not the place in it from one
//! run to the next. So does the extension:
//!
//! - the settings - the pack, how each value meets the field and the values
//!   chosen last in "Find a value" - in the browser's lasting storage, and
//! - the session - the place in the pack, the value that went out last and what
//!   the last press said - in its storage for this browser session.
//!
//! # The form
//!
//! A first line that names the text and its form, then one record a line:
//! fields apart by a tab, a tab, a line break and a backslash in a field
//! written as a backslash and a letter. A text of another form, or none, reads
//! as the defaults: the settings outlive an update of the extension, and an
//! extension that cannot read what an older one wrote starts at the first
//! pack rather than stopping. A record this form does not know is passed over.
//!
//! # A set made for a limit is the session's
//!
//! The values made for a length limit (`D178`) stand where a pack stands, and
//! the program remembers neither the limit nor the place in it from one run to
//! the next. So the limit is kept with the place, in the session, and the
//! settings still name the pack the tester walks after it.

use nkb_app::RECENT_KEPT;
use nkb_core::boundary::{Limit, Unit};
use nkb_core::identity::ValueKey;
use nkb_core::sequence::Position;

use crate::imported::Packs;
use crate::model::{KeptShown, Piece, Pill, Said, SentValue, Tone};

const SETTINGS: &str = "nkb-settings 1";
const SESSION: &str = "nkb-session 1";

/// How a value meets what the field holds: typed in place of all of it, or
/// where the cursor is (the choice "Each value").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Way {
    #[default]
    Replace,
    Insert,
}

impl Way {
    /// The word of the choice, in the settings and from the panel.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Insert => "insert",
        }
    }

    pub fn from_word(word: &str) -> Option<Self> {
        [Self::Replace, Self::Insert]
            .into_iter()
            .find(|way| way.word() == word)
    }
}

/// What the tester chose, kept for good.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// The pack in use, by identifier: `None` for the first built-in pack.
    pub pack: Option<String>,
    pub way: Way,
    /// The values the tester chose last in "Find a value", the most recent
    /// first, at most [`RECENT_KEPT`] and each once (`D106`), by identifiers.
    pub recent: Vec<ValueKey>,
}

impl Settings {
    /// The settings `text` holds. A recent value that does not read as one
    /// (`pack/value`), one written twice and one past [`RECENT_KEPT`] are
    /// passed over, as a record this form does not know is.
    pub fn read(text: &str) -> Self {
        let mut settings = Self::default();
        for record in records(text, SETTINGS) {
            match record.as_slice() {
                [tag, pack] if tag == "pack" => settings.pack = Some(pack.clone()),
                [tag, way] if tag == "way" => {
                    settings.way = Way::from_word(way).unwrap_or_default();
                }
                [tag, key] if tag == "recent" => {
                    if let Some(key) = ValueKey::parse(key)
                        && settings.recent.len() < RECENT_KEPT
                        && !settings.recent.contains(&key)
                    {
                        settings.recent.push(key);
                    }
                }
                _ => {}
            }
        }
        settings
    }

    pub fn write(&self) -> String {
        let mut out = Writer::new(SETTINGS);
        if let Some(pack) = &self.pack {
            out.record(&["pack", pack]);
        }
        out.record(&["way", self.way.word()]);
        for key in &self.recent {
            out.record(&["recent", &key.text()]);
        }
        out.done()
    }
}

/// Where the sequence stands in a pack, with the pack it was counted in: its
/// identifier and version, since a place in another pack names another value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub pack: String,
    pub version: String,
    pub position: Position,
    /// The limit the values were made for, when they are no pack's: the
    /// place is then in those values, whatever pack the settings name.
    pub made: Option<Limit>,
}

/// The value that went out last: which it was, on which day, and the band and
/// the report block as they were said when it went out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastSent {
    pub pack: String,
    pub version: String,
    pub value: String,
    /// The day it went out on, counted from 1970-01-01, so that a copy of it
    /// is the date that was typed.
    pub day: i64,
    /// `pack/value`, the reference the report block and its sentence name.
    pub reference: String,
    /// The limit it was made for, when it was made for one: what makes its
    /// text again.
    pub made: Option<Limit>,
    pub shown: SentValue,
    pub report: String,
}

/// The three texts the extension keeps, read: the settings, the copy of the
/// tester's folder and the session - what the panel's windows stand on.
#[derive(Debug, Clone)]
pub struct Kept {
    pub settings: Settings,
    pub packs: Packs,
    pub session: Session,
}

impl Kept {
    /// Reads the texts as the extension keeps them, an empty one as the
    /// defaults - and the copy as no folder imported.
    #[must_use]
    pub fn read(settings: &str, packs: &str, session: &str) -> Self {
        Self {
            settings: Settings::read(settings),
            packs: Packs::read(packs),
            session: Session::read(session),
        }
    }
}

/// What this browser session holds between two presses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Session {
    pub place: Option<Place>,
    pub last: Option<LastSent>,
    pub said: Vec<Said>,
}

impl Session {
    pub fn read(text: &str) -> Self {
        let mut session = Self::default();
        let mut shown = SentValue::default();
        let mut identity = None;
        let mut report = String::new();
        let (mut made, mut last_made) = (None, None);
        for record in records(text, SESSION) {
            let fields: Vec<&str> = record.iter().map(String::as_str).collect();
            match fields.as_slice() {
                ["place", pack, version, place @ ..] => {
                    session.place = position_of(place).map(|position| Place {
                        pack: (*pack).to_owned(),
                        version: (*version).to_owned(),
                        position,
                        made: None,
                    });
                }
                ["made", limit @ ..] => made = limit_of(limit),
                ["last-made", limit @ ..] => last_made = limit_of(limit),
                ["last", pack, version, value, day, reference] => {
                    identity = day.parse().ok().map(|day| {
                        (
                            (*pack).to_owned(),
                            (*version).to_owned(),
                            (*value).to_owned(),
                            day,
                            (*reference).to_owned(),
                        )
                    });
                }
                ["report", text] => report = (*text).to_owned(),
                ["said", text, tone] => session.said.push(Said {
                    text: (*text).to_owned(),
                    tone: Tone::from_word(tone),
                }),
                fields => read_shown(&mut shown, fields),
            }
        }
        if let Some(place) = session.place.as_mut() {
            place.made = made;
        }
        session.last = identity.map(|(pack, version, value, day, reference)| LastSent {
            pack,
            version,
            value,
            day,
            reference,
            made: last_made,
            shown,
            report,
        });
        session
    }

    pub fn write(&self) -> String {
        let mut out = Writer::new(SESSION);
        if let Some(place) = &self.place {
            let mut record = vec![
                "place".to_owned(),
                place.pack.clone(),
                place.version.clone(),
            ];
            record.extend(position_words(place.position));
            out.record(&record.iter().map(String::as_str).collect::<Vec<_>>());
            if let Some(limit) = place.made {
                out.record(&limit_words("made", limit).each_ref().map(String::as_str));
            }
        }
        if let Some(last) = &self.last {
            out.record(&[
                "last",
                &last.pack,
                &last.version,
                &last.value,
                &last.day.to_string(),
                &last.reference,
            ]);
            if let Some(limit) = last.made {
                out.record(
                    &limit_words("last-made", limit)
                        .each_ref()
                        .map(String::as_str),
                );
            }
            write_shown(&mut out, &last.shown);
            out.record(&["report", &last.report]);
        }
        for said in &self.said {
            out.record(&["said", &said.text, said.tone.word().unwrap_or("")]);
        }
        out.done()
    }
}

/// The records of the band of the value that went out.
fn read_shown(shown: &mut SentValue, fields: &[&str]) {
    let owned = |text: &&str| (*text).to_owned();
    match fields {
        ["name", text] => shown.name = owned(text),
        ["target", text] => shown.target = owned(text),
        ["piece", text, mark] => shown.preview.push(Piece {
            text: owned(text),
            mark: *mark == "mark",
        }),
        ["fact", text] => shown.facts.push(owned(text)),
        ["line", text] => shown.lines.push(owned(text)),
        ["pill", text, tone] => shown.pills.push(Pill::new(text, Tone::from_word(tone))),
        ["kept", pill, tone, sentence] => {
            shown.kept = Some(KeptShown {
                pill: Pill::new(pill, Tone::from_word(tone)),
                sentence: owned(sentence),
                notes: Vec::new(),
                page: String::new(),
            });
        }
        ["note", text] => {
            if let Some(kept) = shown.kept.as_mut() {
                kept.notes.push(owned(text));
            }
        }
        ["page", text] => {
            if let Some(kept) = shown.kept.as_mut() {
                kept.page = owned(text);
            }
        }
        _ => {}
    }
}

fn write_shown(out: &mut Writer, shown: &SentValue) {
    out.record(&["name", &shown.name]);
    out.record(&["target", &shown.target]);
    for piece in &shown.preview {
        out.record(&["piece", &piece.text, if piece.mark { "mark" } else { "" }]);
    }
    for fact in &shown.facts {
        out.record(&["fact", fact]);
    }
    for line in &shown.lines {
        out.record(&["line", line]);
    }
    for pill in &shown.pills {
        out.record(&["pill", &pill.text, pill.tone.word().unwrap_or("")]);
    }
    if let Some(kept) = &shown.kept {
        out.record(&[
            "kept",
            &kept.pill.text,
            kept.pill.tone.word().unwrap_or(""),
            &kept.sentence,
        ]);
        for note in &kept.notes {
            out.record(&["note", note]);
        }
        if !kept.page.is_empty() {
            out.record(&["page", &kept.page]);
        }
    }
}

/// A limit as the record `tag` writes it: the unit's word, then the least and
/// the most, each empty where the limit has none.
pub(crate) fn limit_words(tag: &str, limit: Limit) -> [String; 4] {
    let number = |bound: Option<u32>| bound.map_or_else(String::new, |bound| bound.to_string());
    [
        tag.to_owned(),
        limit.unit().id().to_owned(),
        number(limit.min()),
        number(limit.max()),
    ]
}

/// The limit a record's words after its tag name, or `None` where they name
/// none - another form, a number that is not ASCII digits, no bound.
pub(crate) fn limit_of(words: &[&str]) -> Option<Limit> {
    let bound = |word: &str| -> Result<Option<u32>, ()> {
        if word.is_empty() {
            Ok(None)
        } else if word.bytes().all(|byte| byte.is_ascii_digit()) {
            word.parse().map(Some).map_err(|_| ())
        } else {
            Err(())
        }
    };
    let [unit, least, most] = words else {
        return None;
    };
    Limit::new(Unit::parse(unit)?, bound(least).ok()?, bound(most).ok()?).ok()
}

/// A place a press leaves the sequence at, in words. Only those: a value in
/// flight does not outlive the press, and there is no place without a pack.
fn position_words(position: Position) -> Vec<String> {
    match position {
        Position::Ready { total } => vec!["ready".to_owned(), total.to_string()],
        Position::Running { done, total } => {
            vec!["running".to_owned(), done.to_string(), total.to_string()]
        }
        Position::Exhausted { total, warned } => vec![
            "exhausted".to_owned(),
            total.to_string(),
            if warned { "warned" } else { "unwarned" }.to_owned(),
        ],
        Position::NoPack | Position::Inserting { .. } => Vec::new(),
    }
}

fn position_of(words: &[&str]) -> Option<Position> {
    let number = |word: &str| word.parse::<usize>().ok();
    match words {
        ["ready", total] => Some(Position::Ready {
            total: number(total)?,
        }),
        ["running", done, total] => Some(Position::Running {
            done: number(done)?,
            total: number(total)?,
        }),
        ["exhausted", total, warned] => Some(Position::Exhausted {
            total: number(total)?,
            warned: match *warned {
                "warned" => true,
                "unwarned" => false,
                _ => return None,
            },
        }),
        _ => None,
    }
}

/// The records of `text`, when its first line is `form`, and none otherwise.
pub(crate) fn records(text: &str, form: &str) -> Vec<Vec<String>> {
    let mut lines = text.split('\n');
    if lines.next() != Some(form) {
        return Vec::new();
    }
    lines
        .filter(|line| !line.is_empty())
        .map(|line| line.split('\t').map(unescape).collect())
        .collect()
}

pub(crate) struct Writer {
    out: String,
}

impl Writer {
    pub(crate) fn new(form: &str) -> Self {
        Self {
            out: form.to_owned(),
        }
    }

    pub(crate) fn record(&mut self, fields: &[&str]) {
        self.out.push('\n');
        let escaped: Vec<String> = fields.iter().map(|field| escape(field)).collect();
        self.out.push_str(&escaped.join("\t"));
    }

    pub(crate) fn done(mut self) -> String {
        self.out.push('\n');
        self.out
    }
}

fn escape(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    for character in field.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

fn unescape(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    let mut characters = field.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            out.push(character);
            continue;
        }
        match characters.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_come_back_as_they_were_written() {
        let settings = Settings {
            pack: Some("whitespace".to_owned()),
            way: Way::Insert,
            recent: vec![key("unicode-text/zero-width-space"), key("whitespace/tab")],
        };
        assert_eq!(Settings::read(&settings.write()), settings);
        assert_eq!(
            Settings::read(&Settings::default().write()),
            Settings::default()
        );
    }

    fn key(text: &str) -> ValueKey {
        ValueKey::parse(text).expect("a value's reference")
    }

    #[test]
    fn a_recent_value_that_does_not_read_twice_or_past_the_list_is_passed_over() {
        let mut text = String::from("nkb-settings 1\n");
        for line in [
            "recent\twhitespace/tab",
            "recent\tnot a reference",
            "recent\twhitespace",
            "recent\tWhitespace/tab",
            "recent\twhitespace/tab",
            "recent\twhitespace/tab\textra",
        ] {
            text.push_str(line);
            text.push('\n');
        }
        for at in 0..RECENT_KEPT + 3 {
            text.push_str(&format!("recent\tpack-{at}/value\n"));
        }
        let read = Settings::read(&text).recent;
        assert_eq!(read.len(), RECENT_KEPT);
        assert_eq!(read[0], key("whitespace/tab"));
        assert_eq!(read[1], key("pack-0/value"), "the order written is kept");
        assert_eq!(read.iter().filter(|held| **held == read[0]).count(), 1);
    }

    #[test]
    fn a_text_of_another_form_or_none_reads_as_the_defaults() {
        for text in ["", "garbage", "nkb-settings 2\npack\tx\n", "pack\tx\n"] {
            assert_eq!(Settings::read(text), Settings::default(), "{text:?}");
            assert_eq!(Session::read(text), Session::default(), "{text:?}");
        }
        // A record this form does not know, or a way it does not, is passed over.
        let text = "nkb-settings 1\nlater\tthing\nway\tsideways\npack\tp\n";
        assert_eq!(
            Settings::read(text),
            Settings {
                pack: Some("p".to_owned()),
                way: Way::Replace,
                recent: Vec::new(),
            }
        );
    }

    fn a_session() -> Session {
        let shown = SentValue {
            name: "Tab\tand\nbreak\\".to_owned(),
            target: "into an email field on a.example/form".to_owned(),
            preview: vec![
                Piece {
                    text: "ab".to_owned(),
                    mark: false,
                },
                Piece {
                    text: "\u{2423}".to_owned(),
                    mark: true,
                },
            ],
            facts: vec!["zero-width \u{D7} 3".to_owned()],
            lines: vec!["p/v".to_owned(), "graphemes: 3".to_owned()],
            pills: vec![
                Pill::new("offensive", Tone::Risk),
                Pill::new("x", Tone::Plain),
            ],
            kept: Some(KeptShown {
                pill: Pill::new("kept whole", Tone::Ok),
                sentence: "The field holds the value as it was typed.".to_owned(),
                notes: vec!["one".to_owned(), "two".to_owned()],
                page:
                    "The page marks the field invalid, with no message (read as the value went in)."
                        .to_owned(),
            }),
        };
        Session {
            place: Some(Place {
                pack: "p".to_owned(),
                version: "1.0".to_owned(),
                position: Position::Exhausted {
                    total: 3,
                    warned: true,
                },
                made: Limit::new(Unit::Bytes, Some(2), Some(50)).ok(),
            }),
            last: Some(LastSent {
                pack: "p".to_owned(),
                version: "1.0".to_owned(),
                value: "v".to_owned(),
                day: 20_790,
                reference: "p/v".to_owned(),
                made: Limit::new(Unit::Utf16, None, Some(7)).ok(),
                shown,
                report: "Value:    p/v\nName:     x\n".to_owned(),
            }),
            said: vec![
                Said::plain("End of pack (3/3).".to_owned()),
                Said {
                    text: "risky".to_owned(),
                    tone: Tone::Risk,
                },
            ],
        }
    }

    #[test]
    fn a_session_comes_back_as_it_was_written_with_every_escape() {
        let session = a_session();
        let text = session.write();
        assert_eq!(Session::read(&text), session);
        // One record a line: the tab and the break inside a field are escaped.
        assert!(text.lines().all(|line| !line.contains('\r')));
        assert_eq!(
            text.lines()
                .filter(|line| line.starts_with("name\t"))
                .count(),
            1
        );
    }

    #[test]
    fn every_place_a_press_leaves_comes_back_and_no_other_is_written() {
        for position in [
            Position::Ready { total: 4 },
            Position::Running { done: 2, total: 4 },
            Position::Exhausted {
                total: 4,
                warned: false,
            },
        ] {
            let session = Session {
                place: Some(Place {
                    pack: "p".to_owned(),
                    version: "2.0".to_owned(),
                    position,
                    made: None,
                }),
                ..Session::default()
            };
            assert_eq!(Session::read(&session.write()), session);
        }
        let none = Session {
            place: Some(Place {
                pack: "p".to_owned(),
                version: "1".to_owned(),
                position: Position::NoPack,
                made: None,
            }),
            ..Session::default()
        };
        assert_eq!(Session::read(&none.write()).place, None);
        for broken in ["running\tx\t3", "exhausted\t3\tmaybe", "ready"] {
            let text = format!("{SESSION}\nplace\tp\t1\t{broken}\n");
            assert_eq!(Session::read(&text).place, None, "{broken}");
        }
    }

    #[test]
    fn a_limit_comes_back_with_its_place_and_one_that_names_none_is_dropped() {
        let written = a_session().write();
        let read = Session::read(&written);
        let made = read.place.as_ref().and_then(|place| place.made);
        assert_eq!(made, Limit::new(Unit::Bytes, Some(2), Some(50)).ok());
        assert!(written.contains("\nmade\tbytes\t2\t50\n"), "{written}");
        let place = "place\tboundary\t0.5.0\tready\t9";
        for broken in [
            "made\tbytes\t\t",
            "made\tinches\t\t5",
            "made\tbytes\t+5\t",
            "made\tbytes\t9\t5",
            "made\tbytes\t5",
            "made\tbytes\t\t0",
        ] {
            let text = format!("{SESSION}\n{place}\n{broken}\n");
            let read = Session::read(&text);
            assert_eq!(read.place.map(|place| place.made), Some(None), "{broken}");
        }
        // A limit with no place to belong to is no place either.
        let alone = format!("{SESSION}\nmade\tbytes\t\t5\n");
        assert_eq!(Session::read(&alone).place, None);
    }

    #[test]
    fn a_band_without_the_value_it_belongs_to_is_dropped() {
        let text = format!("{SESSION}\nname\torphan\nreport\tr\n");
        assert_eq!(Session::read(&text).last, None);
    }
}
