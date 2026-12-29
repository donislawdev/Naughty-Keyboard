//! The page of the tools (`D207`, `D228`): which of them is shown, the texts in
//! its boxes and what comes of them, with no window.
//!
//! A box is `tool_text`'s, and what a tool says of its texts is `tool_view`'s,
//! which the extension shows too. This file adds what a page of the main window
//! has around them: the list of the tools with its search, and the answers, kept
//! until a text changes, because counting a full box takes a while.
//!
//! # The texts outlive the window
//!
//! The main window is made at every opening (`main_window`), and a text pasted to
//! be looked at is still wanted after a look at another window. So what the boxes
//! hold is handed out when the window goes ([`ToolsPage::keep`]) and comes back
//! with the next one. It stays in memory and is written nowhere.

use nkb_app::Tool;
use nkb_core::compare::Verdict;
use nkb_core::inspect::Item;
use nkb_core::preview::PREVIEW_LIMIT;

use crate::coded::unmarked;
use crate::i18n::{self, ValuesLabel};
use crate::page::{Changed, Head, Step};
use crate::query::KeyPress;
use crate::side_list::{Icon, Line};
use crate::thing_list::{Group, Thing, ThingList};
use crate::tool_text::{BoxId, Full, ToolText};
use crate::tool_view::{CompareView, Counted, ListRow, compare_view, counted, inspect_rows};

/// What stays of the page when its window goes: the texts, and which tool was
/// shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept {
    texts: [ToolText; 3],
    tool: usize,
}

/// One box as a window draws it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BoxView {
    pub name: &'static str,
    /// The text with a code for what cannot be seen, marked as `coded` marks it.
    pub coded: String,
    /// The same with nothing marked, for a reader who hears it.
    pub plain: String,
    /// How much of a long text the box shows, or empty where that is all of it.
    pub left_out: String,
    /// What there is to say of the text, or nothing while there is none.
    pub counted: Option<Counted>,
    /// The box a person fills next: the first one with no text in it.
    pub next: bool,
}

/// What the comparison says once both boxes hold a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Judged {
    pub sentence: &'static str,
    /// The texts are identical. Every other verdict is a difference, and a
    /// difference is what a tester came to find.
    pub same: bool,
}

/// The page.
#[derive(Debug, Clone)]
pub struct ToolsPage {
    list: ThingList,
    /// The texts and what is counted of each, in the order of [`BoxId::ALL`].
    texts: [ToolText; 3],
    counted: [Counted; 3],
    compared: CompareView,
    /// Goes up with every change of a text, so that a window makes the rows of a
    /// list again only when they may be other ones.
    edits: u64,
}

impl ToolsPage {
    /// The page as it was left.
    #[must_use]
    pub fn new(kept: Kept) -> Self {
        let Kept { texts, tool } = kept;
        let mut page = Self {
            list: ThingList::new(groups(), tool),
            counted: Default::default(),
            compared: compare_view(&[], &[]),
            texts,
            edits: 0,
        };
        page.count_all();
        page
    }

    /// Hands the texts over: the window goes.
    pub fn keep(&mut self) -> Kept {
        Kept {
            texts: std::mem::take(&mut self.texts),
            tool: self.list.chosen(),
        }
    }

    // The list, with the search over it.

    /// A key press for the search. The answer says whether it was one, and what
    /// changed.
    pub fn press(&mut self, press: KeyPress<'_>) -> (bool, Changed) {
        self.list.press(press)
    }

    /// Clears the search. The answer says whether there was one.
    pub fn wipe(&mut self) -> bool {
        self.list.wipe()
    }

    /// A click on a line of the list.
    pub fn pick(&mut self, row: usize) -> Changed {
        self.list.pick(row)
    }

    /// Moves in the list.
    pub fn step(&mut self, step: Step) -> Changed {
        self.list.step(step)
    }

    /// Enter in the list: `None` when it goes to the box of the tool that is
    /// shown.
    pub fn enter(&mut self) -> Option<Changed> {
        self.list.enter()
    }

    /// The tool after the one that is shown, round to the first.
    pub fn next_tool(&mut self) -> Changed {
        self.list.show(self.tool().next().index())
    }

    /// The tool before the one that is shown, round to the last.
    pub fn previous_tool(&mut self) -> Changed {
        self.list.show(self.tool().previous().index())
    }

    // The boxes.

    /// The box at `at` on the page of the tool that is shown.
    #[must_use]
    pub fn box_at(&self, at: usize) -> Option<BoxId> {
        BoxId::of(self.tool()).get(at).copied()
    }

    /// Text typed at the end of a box.
    ///
    /// # Errors
    ///
    /// [`Full`] when the box takes no more, and nothing went in.
    pub fn typed(&mut self, into: BoxId, text: &str) -> Result<Changed, Full> {
        self.texts[into.place()].type_text(text)?;
        Ok(self.text_changed(into))
    }

    /// What a paste brought, at the end of a box.
    ///
    /// # Errors
    ///
    /// [`Full`] when the box would hold too much with it, and nothing went in.
    pub fn pasted(&mut self, into: BoxId, items: Vec<Item>) -> Result<Changed, Full> {
        self.texts[into.place()].append(items)?;
        Ok(self.text_changed(into))
    }

    /// Takes away the last thing a person sees in a box.
    pub fn erase_last(&mut self, from: BoxId) -> Changed {
        if self.texts[from.place()].erase_last() {
            self.text_changed(from)
        } else {
            Changed::NOTHING
        }
    }

    /// Empties a box.
    pub fn clear(&mut self, of: BoxId) -> Changed {
        if self.texts[of.place()].clear() {
            self.text_changed(of)
        } else {
            Changed::NOTHING
        }
    }

    /// How much more a box takes.
    #[must_use]
    pub fn room(&self, of: BoxId) -> usize {
        self.texts[of.place()].room()
    }

    fn text_changed(&mut self, of: BoxId) -> Changed {
        self.counted[of.place()] = counted(self.text(of).items());
        if of != BoxId::Inspect {
            self.compare_again();
        }
        self.edits += 1;
        Changed::VALUE
    }

    fn count_all(&mut self) {
        self.counted = BoxId::ALL.map(|of| counted(self.text(of).items()));
        self.compare_again();
        self.edits += 1;
    }

    fn compare_again(&mut self) {
        self.compared = compare_view(
            self.text(BoxId::First).items(),
            self.text(BoxId::Second).items(),
        );
    }

    /// The windows speak another language now.
    pub fn reword(&mut self) -> Changed {
        self.list.reword(groups());
        self.count_all();
        Changed::ALL
    }

    // What the window draws.

    #[must_use]
    pub const fn list(&self) -> &ThingList {
        &self.list
    }

    #[must_use]
    pub fn lines(&self) -> Vec<Line> {
        self.list.lines(None)
    }

    /// The tool that is shown. The list has one line for each of [`Tool::ALL`].
    #[must_use]
    pub fn tool(&self) -> Tool {
        Tool::at(self.list.chosen()).unwrap_or(Tool::Inspect)
    }

    #[must_use]
    pub fn head(&self) -> Head {
        let tool = self.tool();
        Head {
            name: i18n::tool_words(tool).0.to_owned(),
            about: i18n::tool_about(tool).to_owned(),
            ..Head::default()
        }
    }

    /// What a box holds.
    #[must_use]
    pub fn text(&self, of: BoxId) -> &ToolText {
        &self.texts[of.place()]
    }

    /// The boxes of the tool that is shown.
    #[must_use]
    pub fn boxes(&self) -> Vec<BoxView> {
        let boxes = BoxId::of(self.tool());
        let next = boxes.iter().find(|of| self.text(**of).is_empty());
        boxes
            .iter()
            .map(|of| {
                let text = self.text(*of);
                let (coded, total) = text.coded();
                BoxView {
                    name: of.name(),
                    plain: unmarked(&coded),
                    coded,
                    left_out: total
                        .map(|total| i18n::preview_elided(PREVIEW_LIMIT, total))
                        .unwrap_or_default(),
                    counted: (!text.is_empty()).then(|| self.counted[of.place()].clone()),
                    next: next == Some(of),
                }
            })
            .collect()
    }

    /// The verdict of the comparison, once both boxes hold a text.
    #[must_use]
    pub fn judged(&self) -> Option<Judged> {
        let verdict = self.compared.verdict;
        verdict
            .filter(|_| self.tool() == Tool::Compare)
            .map(|verdict| Judged {
                sentence: self.compared.sentence,
                same: verdict == Verdict::Identical,
            })
    }

    /// How many rows the list under the boxes has.
    #[must_use]
    pub fn row_count(&self) -> usize {
        match self.tool() {
            Tool::Inspect => self.text(BoxId::Inspect).items().len(),
            Tool::Compare => self.compared.rows.len(),
        }
    }

    /// The rows of that list from `first`, `many` at most.
    #[must_use]
    pub fn rows(&self, first: usize, many: usize) -> Vec<ListRow> {
        match self.tool() {
            Tool::Inspect => inspect_rows(self.text(BoxId::Inspect).items(), first, many),
            Tool::Compare => {
                let rows = self.compared.rows.iter().skip(first).take(many);
                rows.cloned().collect()
            }
        }
    }

    /// What stands in place of that list while it has no row: what to do, or why
    /// there is nothing to list. Empty where the verdict says it.
    #[must_use]
    pub fn nothing(&self) -> &str {
        match (self.tool(), self.row_count()) {
            (Tool::Inspect, 0) => i18n::inspect_empty(),
            (Tool::Compare, 0) if self.compared.verdict.is_none() => self.compared.sentence,
            (Tool::Compare, 0) => &self.compared.empty,
            _ => "",
        }
    }

    /// Another number whenever a text is another one.
    #[must_use]
    pub const fn edits(&self) -> u64 {
        self.edits
    }
}

/// The list as a table. A tool added to [`Tool::ALL`] stands here by itself, in
/// the only group there is so far.
fn groups() -> Vec<Group> {
    vec![Group {
        name: i18n::values_label(ValuesLabel::Text).to_owned(),
        icon: Icon::Text,
        things: Tool::ALL
            .into_iter()
            .map(|tool| {
                let (name, about) = i18n::tool_words(tool);
                Thing {
                    name: name.to_owned(),
                    about: about.to_owned(),
                    ..Thing::default()
                }
            })
            .collect(),
    }]
}

#[cfg(test)]
mod tests;
