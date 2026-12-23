//! "Tools" in the panel: the program's Tools window (`D207`) - the inspector
//! of a text and the comparison of two - over the boxes and the answers the
//! palette's window uses (`nkb_adapters::tool_text`, `nkb_adapters::tool_view`).
//!
//! # The window is an object here, not a text the panel keeps
//!
//! "Find a value" and the length limit hand their place back and forth as a
//! text (`find.rs`, `limit.rs`). A box of this window holds up to 65 536 code
//! points, and a surrogate without its partner among them, which no string of
//! this module can hold. So the panel makes one [`ToolsWindow`] and asks it.
//! It lives as long as the panel is open: the texts stay when the window
//! closes over them, as in the program, and nothing of them is ever stored.
//!
//! # Boxes, not text fields
//!
//! For the reason the program's window has none (`tool_text.rs`), and one of
//! the browser's own: a text field turns CR LF and CR into LF, so an
//! inspector reading one would show a text nobody pasted. The panel hands
//! over the code units the browser gives with a paste, one by one.
//!
//! Firefox on Windows and macOS makes that change to every paste before any page sees
//! it, a box of ours included (measured on 162, 2026-12-23, where Chrome hands
//! the clipboard over as it is). Nothing here can undo it, so the box says it.
//!
//! # Only the rows asked for
//!
//! The model says how many rows the list has, and the view asks for the ones
//! near what is in view ([`ToolsWindow::rows`]), as the program's list does.

use nkb_adapters::i18n::{self, PacksLabel, PasteNote, ToolsLabel, packs_label};
use nkb_adapters::query::{BACKSPACE, KeyPress, is_shortcut, is_typed_text};
use nkb_adapters::tool_text::{BOX_LIMIT, Full, ToolText};
use nkb_adapters::tool_view::{
    CompareView, FactLine, ListRow, NO_CELL, compare_view, inspect_facts, inspect_rows,
};
use nkb_app::Tool;
use nkb_core::compare::Verdict;
use nkb_core::hotkeys::Convention;
use nkb_core::inspect::{Item, items_of_utf16};
use nkb_core::preview::PREVIEW_LIMIT;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::find::{Key, key_of};
use crate::json;
use crate::model::{Piece, Pill, Tone, pieces};

const LINE_FEED: Item = Item::Scalar('\n');

/// One box of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BoxId {
    /// The inspector's.
    Text,
    /// The comparison's two.
    First,
    Second,
}

impl BoxId {
    const ALL: [Self; 3] = [Self::Text, Self::First, Self::Second];

    /// Where the box's text stands in the window's.
    const fn place(self) -> usize {
        match self {
            Self::Text => 0,
            Self::First => 1,
            Self::Second => 2,
        }
    }

    /// The box's name between this module and the panel's script.
    const fn part(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::First => "first",
            Self::Second => "second",
        }
    }

    const fn label(self) -> ToolsLabel {
        match self {
            Self::Text => ToolsLabel::TextBox,
            Self::First => ToolsLabel::FirstBox,
            Self::Second => ToolsLabel::SecondBox,
        }
    }

    fn named(part: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.part() == part)
    }

    /// The boxes `tool` shows, from the top.
    const fn of(tool: Tool) -> &'static [Self] {
        match tool {
            Tool::Inspect => &[Self::Text],
            Tool::Compare => &[Self::First, Self::Second],
        }
    }
}

/// The Tools window of the panel: what its boxes hold, for as long as the
/// panel is open.
#[wasm_bindgen]
pub struct ToolsWindow {
    convention: Convention,
    /// Whether the browser makes every line end of a paste an LF.
    evens_line_ends: bool,
    tool: Tool,
    /// The texts, in the order of [`BoxId::ALL`].
    texts: [ToolText; 3],
    /// Which of the texts hold a paste whose line ends the browser changed.
    evened: [bool; 3],
    /// The box of the comparison the keyboard goes to.
    compared: BoxId,
    /// The inspector's facts and the comparison, made when a text of theirs
    /// changes and not at every drawing: a full box takes a while to count.
    facts: Vec<FactLine>,
    comparison: CompareView,
    /// What came of a paste or a key that put nothing in a box.
    note: String,
}

#[wasm_bindgen]
impl ToolsWindow {
    /// The window with empty boxes, in `browser` (`firefox` or `chromium`) on
    /// the system the browser names `system` (`mac`, `win`, `linux`), which
    /// decide the name of the paste key and what a paste loses.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(browser: &str, system: &str) -> Self {
        Self {
            convention: match system {
                "mac" => Convention::MacOs,
                _ => Convention::Linux,
            },
            evens_line_ends: browser == "firefox" && matches!(system, "win" | "mac"),
            tool: Tool::Inspect,
            texts: Default::default(),
            evened: [false; 3],
            compared: BoxId::First,
            facts: inspect_facts(&[]),
            comparison: compare_view(&[], &[]),
            note: String::new(),
        }
    }

    /// What the panel draws of the window but the rows of its list, as JSON
    /// text: `count` says how many of those there are.
    #[must_use]
    pub fn model(&self) -> String {
        let tools = Tool::ALL.into_iter().map(|tool| {
            let (label, detail) = i18n::tool_words(tool);
            json::Object::new()
                .text("label", label)
                .text("detail", detail)
                .flag("on", tool == self.tool)
                .close()
        });
        let boxes = BoxId::of(self.tool).iter().map(|&one| self.box_model(one));
        let (facts, count, empty) = match self.tool {
            Tool::Inspect => (
                &self.facts,
                self.text(BoxId::Text).items().len(),
                i18n::inspect_empty(),
            ),
            Tool::Compare => (
                &self.comparison.facts,
                self.comparison.rows.len(),
                self.comparison.empty.as_str(),
            ),
        };
        json::Object::new()
            .text("heading", i18n::tools_label(ToolsLabel::Heading))
            .text("close", packs_label(PacksLabel::Close))
            .raw("tools", &json::array(tools))
            .raw("boxes", &json::array(boxes))
            .raw("facts", &json::array(facts.iter().map(fact)))
            .or_null("verdict", self.verdict())
            .number("count", count)
            .text("empty", empty)
            .text("note", &self.note)
            .raw("hints", &json::array(hints()))
            .close()
    }

    /// The rows of the list from `first`, counted from 0, `many` at most, as
    /// JSON text.
    #[must_use]
    pub fn rows(&self, first: u32, many: u32) -> String {
        let whole = |number: u32| usize::try_from(number).unwrap_or(usize::MAX);
        let (first, many) = (whole(first), whole(many));
        match self.tool {
            Tool::Inspect => {
                let rows = inspect_rows(self.text(BoxId::Text).items(), first, many);
                json::array(rows.iter().map(row))
            }
            Tool::Compare => {
                let rows = self.comparison.rows.iter().skip(first).take(many);
                json::array(rows.map(row))
            }
        }
    }

    /// A key pressed in the box with the keyboard: `key` as the browser names
    /// it, with the `modifiers` held among `control`, `alt` and `meta`. JSON
    /// text: `taken`, whether the key was the window's, and `close`.
    ///
    /// Enter types a line feed, since a box holds lines too. Paste is not a
    /// key here: the browser says it with an event of its own ([`Self::paste`]).
    pub fn key(&mut self, key: &str, modifiers: Vec<String>) -> String {
        let (taken, close) = match key_of(key, &modifiers) {
            Key::Escape => (true, true),
            Key::Enter => (self.typed("\n"), false),
            Key::Query(KeyPress {
                text: BACKSPACE, ..
            }) => (self.erased(), false),
            Key::Query(press) if !is_shortcut(press) && is_typed_text(press.text) => {
                (self.typed(press.text), false)
            }
            Key::Query(_) | Key::Up | Key::Down | Key::Left | Key::Right | Key::Other => {
                (false, false)
            }
        };
        json::Object::new()
            .flag("taken", taken)
            .flag("close", close)
            .close()
    }

    /// A paste into the box with the keyboard: the UTF-16 code units the
    /// browser gave with it, whole or nothing.
    pub fn paste(&mut self, units: &[u16]) {
        let items = items_of_utf16(units);
        if items.is_empty() {
            self.note = i18n::paste_note(&PasteNote::NoText);
            return;
        }
        let into = self.keyboard();
        let full = self.text(into).room() == 0;
        let evened = self.evens_line_ends && items.contains(&LINE_FEED);
        match self.text_mut(into).append(items) {
            Ok(()) => {
                self.evened[into.place()] |= evened;
                self.changed(into);
            }
            Err(Full) => {
                self.note = i18n::paste_note(&if full {
                    PasteNote::Full { most: BOX_LIMIT }
                } else {
                    PasteNote::TooLong { most: BOX_LIMIT }
                });
            }
        }
    }

    /// How many code units of a paste are worth handing over: a text with
    /// more never fits a box, and is refused by its start.
    #[must_use]
    pub fn paste_reach() -> usize {
        BOX_LIMIT * 2 + 1
    }

    /// A click on `part` of the window: a box, which takes the keyboard,
    /// `tool` with its place `at` in the list of tools, or `clear` with the
    /// place of the box among the ones shown.
    pub fn click(&mut self, part: &str, at: u32) {
        let at = usize::try_from(at).unwrap_or(usize::MAX);
        match part {
            "tool" => self.show(Tool::at(at)),
            "clear" => self.empty(BoxId::of(self.tool).get(at).copied()),
            part => self.give_keyboard(BoxId::named(part)),
        }
    }
}

impl ToolsWindow {
    fn text(&self, of: BoxId) -> &ToolText {
        &self.texts[of.place()]
    }

    fn text_mut(&mut self, of: BoxId) -> &mut ToolText {
        &mut self.texts[of.place()]
    }

    /// The tool the tester chose, or nothing where there is none.
    fn show(&mut self, tool: Option<Tool>) {
        if let Some(tool) = tool {
            self.tool = tool;
            self.note.clear();
        }
    }

    /// Empties a box, which takes the keyboard for the next text.
    fn empty(&mut self, one: Option<BoxId>) {
        self.give_keyboard(one);
        if let Some(one) = one
            && self.text_mut(one).clear()
        {
            self.changed(one);
        }
    }

    /// The box the keyboard types into.
    const fn keyboard(&self) -> BoxId {
        match self.tool {
            Tool::Inspect => BoxId::Text,
            Tool::Compare => self.compared,
        }
    }

    fn give_keyboard(&mut self, one: Option<BoxId>) {
        if let Some(one @ (BoxId::First | BoxId::Second)) = one {
            self.compared = one;
        }
    }

    /// Text typed into the box with the keyboard. Always the window's key: a
    /// full box says why nothing went in.
    fn typed(&mut self, text: &str) -> bool {
        let into = self.keyboard();
        match self.text_mut(into).type_text(text) {
            Ok(()) => self.changed(into),
            Err(Full) => self.note = i18n::paste_note(&PasteNote::Full { most: BOX_LIMIT }),
        }
        true
    }

    fn erased(&mut self) -> bool {
        let from = self.keyboard();
        if self.text_mut(from).erase_last() {
            self.changed(from);
        }
        true
    }

    /// A box holds another text: what its tool says of it is made again, and
    /// the note goes, since it was about the text before. A text without a
    /// line feed has none the browser changed.
    fn changed(&mut self, of: BoxId) {
        self.note.clear();
        self.evened[of.place()] &= self.text(of).items().contains(&LINE_FEED);
        if of == BoxId::Text {
            self.facts = inspect_facts(self.text(of).items());
        } else {
            self.comparison = compare_view(
                self.text(BoxId::First).items(),
                self.text(BoxId::Second).items(),
            );
        }
    }

    fn box_model(&self, one: BoxId) -> String {
        let text = self.text(one);
        let (shown, total) = text.shown();
        json::Object::new()
            .text("part", one.part())
            .text("label", i18n::tools_label(one.label()))
            .raw(
                "pieces",
                &json::array(pieces(&shown).iter().map(Piece::json)),
            )
            .text_if(
                "note",
                total
                    .map(|total| i18n::preview_elided(PREVIEW_LIMIT, total))
                    .as_deref(),
            )
            .text_if(
                "warning",
                self.evened[one.place()].then(i18n::evened_line_ends),
            )
            .text("placeholder", &i18n::box_placeholder_on(self.convention))
            .text("clear", i18n::tools_label(ToolsLabel::Clear))
            .flag("empty", text.is_empty())
            .flag("keyboard", one == self.keyboard())
            .close()
    }

    /// The comparison's verdict, or what to do while a box is empty: `null`
    /// in the inspector, which judges nothing.
    fn verdict(&self) -> Option<String> {
        if self.tool == Tool::Inspect {
            return None;
        }
        let made = json::Object::new().text("sentence", self.comparison.sentence);
        Some(match self.comparison.verdict {
            None => made.close(),
            Some(verdict) => {
                let tone = match verdict {
                    Verdict::Identical => Tone::Ok,
                    _ => Tone::Risk,
                };
                made.raw("pill", &Pill::new(i18n::verdict_pill(verdict), tone).json())
                    .close()
            }
        })
    }
}

fn fact(line: &FactLine) -> String {
    json::Object::new()
        .text("label", line.label)
        .text("value", &line.value)
        .close()
}

/// A row of the list as the panel draws it, on two lines: the character, its
/// code point and its name, and under them what the program's list has in
/// columns the panel is too narrow for.
fn row(row: &ListRow) -> String {
    if row.heading {
        return json::Object::new()
            .flag("heading", true)
            .text("name", &row.name)
            .close();
    }
    json::Object::new()
        .text("shown", &row.shown)
        .flag("mark", row.invisible)
        .text_if("codePoint", known(&row.code_point))
        .text("name", &row.name)
        .flag("broken", row.broken)
        .text("detail", &detail(row))
        .close()
}

/// The cell, unless it is the dash that says there is nothing to put in it.
fn known(cell: &str) -> Option<&str> {
    (cell != NO_CELL).then_some(cell)
}

/// The second line of a row: which text or grapheme the character is in, its
/// category and its bytes, each after its word.
fn detail(row: &ListRow) -> String {
    let label = i18n::tools_label;
    let side = [
        (ToolsLabel::FirstSide, ToolsLabel::FirstBox),
        (ToolsLabel::SecondSide, ToolsLabel::SecondBox),
    ]
    .into_iter()
    .find(|(side, _)| label(*side) == row.lead)
    .map(|(_, named)| label(named).to_owned());
    let grapheme = || {
        row.grapheme
            .map(|number| format!("{} {number}", label(ToolsLabel::ColumnGrapheme)))
    };
    let cell =
        |name: ToolsLabel, cell: &str| known(cell).map(|cell| format!("{} {cell}", label(name)));
    [
        side.or_else(grapheme),
        cell(ToolsLabel::ColumnCategory, &row.category),
        cell(ToolsLabel::ColumnUtf8, &row.utf8),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" \u{b7} ")
}

/// The keys the window names at its foot. The next tool has no key here: the
/// browser keeps `Ctrl+Tab` for its own tabs.
fn hints() -> impl Iterator<Item = String> {
    [
        (
            packs_label(PacksLabel::KeyArrows),
            i18n::tools_label(ToolsLabel::ScrollList),
        ),
        (
            packs_label(PacksLabel::KeyEscape),
            packs_label(PacksLabel::Close),
        ),
    ]
    .into_iter()
    .map(|(key, does)| {
        json::Object::new()
            .text("key", key)
            .text("does", does)
            .close()
    })
}

#[cfg(test)]
mod tests;
