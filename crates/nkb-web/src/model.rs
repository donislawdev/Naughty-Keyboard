//! What the side panel shows, as the panel's view reads it: the shape of
//! `Model` in `extension/src/panel-view.js`, member for member. Every text is
//! finished here, and the view only draws it.
//!
//! A struct for each typedef of the view rather than JSON written in one
//! place, so that a band is built where its facts are and written the same
//! way wherever it is built.

use nkb_adapters::i18n::action_name;
use nkb_core::hotkeys::HotkeyAction;

use crate::json::{Object, array, texts};

/// How a pill or a sentence is coloured: the risk colour, the colour of a
/// value kept whole, or neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Risk,
    Ok,
}

impl Tone {
    /// The view's word, or none for a plain one.
    pub const fn word(self) -> Option<&'static str> {
        match self {
            Self::Plain => None,
            Self::Risk => Some("risk"),
            Self::Ok => Some("ok"),
        }
    }

    pub fn from_word(word: &str) -> Self {
        match word {
            "risk" => Self::Risk,
            "ok" => Self::Ok,
            _ => Self::Plain,
        }
    }
}

/// A run of a value's preview: `mark` is a stand-in for a character a reader
/// cannot see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub text: String,
    pub mark: bool,
}

impl Piece {
    pub fn json(&self) -> String {
        let object = Object::new().text("text", &self.text);
        if self.mark {
            object.flag("mark", true)
        } else {
            object
        }
        .close()
    }
}

/// A preview line as runs: the stand-in characters apart from the rest.
pub fn pieces(line: &str) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    for character in line.chars() {
        let mark = character == nkb_core::preview::MARKER;
        match pieces.last_mut() {
            Some(last) if last.mark == mark => last.text.push(character),
            _ => pieces.push(Piece {
                text: character.to_string(),
                mark,
            }),
        }
    }
    pieces
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pill {
    pub text: String,
    pub tone: Tone,
}

impl Pill {
    pub fn new(text: &str, tone: Tone) -> Self {
        Self {
            text: text.to_owned(),
            tone,
        }
    }

    pub fn json(&self) -> String {
        Object::new()
            .text("text", &self.text)
            .text_if("tone", self.tone.word())
            .close()
    }
}

/// A button: `does` is what a click hands on, with `value`, and `action` what
/// the click does in words, for the tooltip and a screen reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    pub label: String,
    pub does: &'static str,
    pub value: Option<String>,
    pub action: Option<String>,
    pub enabled: bool,
    /// The way an arrow that walks the pack points: `back` or `skip`.
    pub arrow: Option<&'static str>,
    /// The word a Copy button says for a moment after it copied.
    pub done: Option<String>,
}

impl Button {
    pub fn new(label: &str, does: &'static str, action: &str) -> Self {
        Self {
            label: label.to_owned(),
            does,
            value: None,
            action: Some(action.to_owned()),
            enabled: true,
            arrow: None,
            done: None,
        }
    }

    pub fn json(&self) -> String {
        let object = Object::new()
            .text("label", &self.label)
            .text("does", self.does)
            .text_if("value", self.value.as_deref())
            .text_if("action", self.action.as_deref())
            .text_if("arrow", self.arrow)
            .text_if("done", self.done.as_deref());
        if self.enabled {
            object
        } else {
            object.flag("enabled", false)
        }
        .close()
    }
}

/// The value the next press types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextValue {
    pub name: String,
    pub pills: Vec<Pill>,
    pub copy: Button,
    pub preview: Vec<Piece>,
    pub facts: Vec<String>,
    pub breaks: String,
}

impl NextValue {
    fn json(&self) -> String {
        Object::new()
            .text("name", &self.name)
            .raw("pills", &array(self.pills.iter().map(Pill::json)))
            .raw("copy", &self.copy.json())
            .raw("preview", &array(self.preview.iter().map(Piece::json)))
            .raw("facts", &texts(&self.facts))
            .text("breaks", &self.breaks)
            .close()
    }
}

/// The band of the next value: its heading, the two arrows, the value, which
/// is not there at the end of a pack, and what the shortcuts that step back
/// and repeat would type. Those lines are the band's, not the value's: at the
/// end of a pack there is still a value behind to go back to and one to repeat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Next {
    pub heading: String,
    pub back: Button,
    pub skip: Button,
    pub value: Option<NextValue>,
    pub lines: Vec<String>,
}

impl Next {
    fn json(&self) -> String {
        Object::new()
            .text("heading", &self.heading)
            .raw("back", &self.back.json())
            .raw("skip", &self.skip.json())
            .or_null("value", self.value.as_ref().map(NextValue::json))
            .raw("lines", &texts(&self.lines))
            .close()
    }
}

/// What the field kept, as the band of the value that went out says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptShown {
    pub pill: Pill,
    pub sentence: String,
    pub notes: Vec<String>,
    /// What the page says of the field, and when that was read: empty where
    /// it says nothing (`page_note`).
    pub page: String,
}

impl KeptShown {
    fn json(&self) -> String {
        Object::new()
            .raw("pill", &self.pill.json())
            .text("sentence", &self.sentence)
            .raw("notes", &texts(&self.notes))
            .text("page", &self.page)
            .close()
    }
}

/// The value that went out last, every line finished.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SentValue {
    pub name: String,
    pub target: String,
    pub preview: Vec<Piece>,
    pub facts: Vec<String>,
    pub lines: Vec<String>,
    pub pills: Vec<Pill>,
    pub kept: Option<KeptShown>,
}

impl SentValue {
    pub fn json(&self) -> String {
        Object::new()
            .text("name", &self.name)
            .text("target", &self.target)
            .raw("preview", &array(self.preview.iter().map(Piece::json)))
            .raw("facts", &texts(&self.facts))
            .raw("lines", &texts(&self.lines))
            .raw("pills", &array(self.pills.iter().map(Pill::json)))
            .or_null("kept", self.kept.as_ref().map(KeptShown::json))
            .close()
    }
}

/// A heading that folds what stands under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fold {
    pub label: String,
    pub open: bool,
    pub does: &'static str,
    pub action: String,
}

impl Fold {
    fn json(&self) -> String {
        Object::new()
            .text("label", &self.label)
            .flag("open", self.open)
            .text("does", self.does)
            .text("action", &self.action)
            .close()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub fold: Fold,
    pub copy: Button,
    pub text: String,
}

impl Report {
    fn json(&self) -> String {
        Object::new()
            .raw("fold", &self.fold.json())
            .raw("copy", &self.copy.json())
            .text("text", &self.text)
            .close()
    }
}

/// The band of the value that went out last, or of none yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Last {
    pub fold: Fold,
    pub empty: String,
    /// Whether `empty` asks the tester to set the shortcut that types a
    /// value - the browser starts some of the extension's shortcuts unset -
    /// and so needs the way to the browser's page of shortcuts beside it
    /// (`UX-GUI-107`).
    pub asks: bool,
    pub copy: Option<Button>,
    pub value: Option<SentValue>,
    pub report: Option<Report>,
}

impl Last {
    fn json(&self) -> String {
        Object::new()
            .raw("fold", &self.fold.json())
            .text("empty", &self.empty)
            .flag("asks", self.asks)
            .or_null("copy", self.copy.as_ref().map(Button::json))
            .or_null("value", self.value.as_ref().map(SentValue::json))
            .or_null("report", self.report.as_ref().map(Report::json))
            .close()
    }
}

/// A choice of one of a few ways.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub label: String,
    pub options: Vec<Button>,
    pub chosen: usize,
}

impl Choice {
    fn json(&self) -> String {
        Object::new()
            .text("label", &self.label)
            .raw("options", &array(self.options.iter().map(Button::json)))
            .number("chosen", self.chosen)
            .close()
    }
}

/// A sentence of the line at the bottom of the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    pub tone: Tone,
}

impl Said {
    pub fn plain(text: String) -> Self {
        Self {
            text,
            tone: Tone::Plain,
        }
    }

    pub fn json(&self) -> String {
        Object::new()
            .text("text", &self.text)
            .text_if("tone", self.tone.word())
            .close()
    }
}

/// The shortcuts that open a menu of the browser and so never reach the
/// extension: the commands that have them, by the names the browser has
/// them under, and the sentence that says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakenKeys {
    pub actions: Vec<String>,
    pub said: String,
}

impl TakenKeys {
    fn json(&self) -> String {
        Object::new()
            .raw("actions", &texts(&self.actions))
            .text("said", &self.said)
            .close()
    }
}

/// The whole panel. The list of shortcuts is the browser's own and the
/// panel's script adds it, so it is `null` here. The pack's name opens
/// "Find a value", as a click on it does in the palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub title: String,
    pub counter: String,
    /// The word after the counter that says what it counts, empty with no
    /// counter (`UX-GUI-103`).
    pub counter_word: String,
    pub next: Option<Next>,
    pub last: Last,
    pub choices: Vec<Choice>,
    pub taken: Option<TakenKeys>,
    pub said: Vec<Said>,
}

impl Model {
    pub fn json(&self) -> String {
        Object::new()
            .text("title", &self.title)
            .raw(
                "opens",
                &Button::new(
                    &self.title,
                    "open-packs",
                    action_name(HotkeyAction::OpenPacks),
                )
                .json(),
            )
            .text("counter", &self.counter)
            .text("counted", &self.counter_word)
            .or_null("next", self.next.as_ref().map(Next::json))
            .raw("form", &crate::form::offer())
            .raw("last", &self.last.json())
            .raw("choices", &array(self.choices.iter().map(Choice::json)))
            .raw("keys", "null")
            .or_null("taken", self.taken.as_ref().map(TakenKeys::json))
            .raw("said", &array(self.said.iter().map(Said::json)))
            .raw("links", &crate::about::links())
            .close()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preview_line_splits_into_runs_of_stand_ins_and_the_rest() {
        let marker = nkb_core::preview::MARKER;
        let line = format!("ab{marker}{marker}c");
        assert_eq!(
            pieces(&line),
            [
                Piece {
                    text: "ab".to_owned(),
                    mark: false
                },
                Piece {
                    text: format!("{marker}{marker}"),
                    mark: true
                },
                Piece {
                    text: "c".to_owned(),
                    mark: false
                },
            ]
        );
        assert!(pieces("").is_empty());
    }

    #[test]
    fn a_button_writes_only_what_it_has() {
        let mut button = Button::new("Copy", "copy-next", "Copy the next value");
        assert_eq!(
            button.json(),
            r#"{"label":"Copy","does":"copy-next","action":"Copy the next value"}"#
        );
        button.enabled = false;
        button.arrow = Some("back");
        button.value = Some("p/v".to_owned());
        assert_eq!(
            button.json(),
            r#"{"label":"Copy","does":"copy-next","value":"p/v","action":"Copy the next value","arrow":"back","enabled":false}"#
        );
    }
}
