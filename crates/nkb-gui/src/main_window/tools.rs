//! The page of the tools on the main window (`D207`): what `tools_page` decided,
//! moved into what the view draws, and the paste into a box, which is the one
//! place the program reads the clipboard (`tools/paste.rs`).
//!
//! # Where the keyboard is
//!
//! A box takes the keyboard itself, so this page asks the window where it is, as
//! the page of the generators does. In a box a letter is typed, Enter is a new
//! line and the arrows scroll what the tool says of the text, which is longer
//! than a screen. Escape, the pages and the search stay the window's.
//!
//! # The rows are made as they scroll into view
//!
//! A text of the longest a box takes has 65 536 characters, and a row for each
//! would be made at every key. So the list is given a model that makes the rows
//! it is asked for, a block at a time (`tools/signs.rs`).

mod keys;
mod paste;
mod signs;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use nkb_adapters::i18n::{self, PasteNote};
use nkb_adapters::page::{Changed, Step};
use nkb_adapters::query::KeyPress;
use nkb_adapters::tool_text::{BOX_LIMIT, BoxId, Full};
use nkb_adapters::tools_page::{BoxView, Kept, ToolsPage};
use nkb_app::Tool;
use nkb_app::ports::PasteError;
use slint::{ComponentHandle as _, ModelRc, VecModel};

use super::pages::{Came, Listed, Shown, Side, head, look_at, mark, row};
use super::{Open, SELDOM};
use crate::callbacks::on;
use crate::focus::POLL;
use crate::live::InUseNow;
use crate::look::{MainWindow, SaidKind, Scrolled, ToolBox, ToolsData};
use crate::rows::put;
use keys::Meaning;
pub use paste::PASTE_WAIT;
use paste::Reading;
use signs::Signs;

/// More screens than the longest list has: to its end, or back to its start.
const ALL_SCREENS: i32 = 1 << 20;

/// A paste whose read is still under way, and the box it goes into.
struct Pending {
    reading: Reading,
    into: BoxId,
}

/// The page, and its rows, kept between changes so that only what is new is made
/// - and so that the box with the keyboard keeps it.
pub struct Tools {
    page: Rc<RefCell<ToolsPage>>,
    boxes: Rc<VecModel<ToolBox>>,
    signs: Rc<Signs>,
    /// What the rows were made of: the tool, and the texts as they were then.
    listed: Cell<Option<(Tool, u64)>>,
    pending: RefCell<Option<Pending>>,
    /// What a paste came to, as the window says it, until the text changes.
    noted: RefCell<String>,
}

impl Tools {
    /// Gives the window the rows of the page, none of them drawn yet.
    #[must_use]
    pub fn on(window: &MainWindow, kept: Kept) -> Self {
        let page = Rc::new(RefCell::new(ToolsPage::new(kept)));
        let tools = Self {
            signs: Rc::new(Signs::of(Rc::clone(&page))),
            page,
            boxes: Rc::default(),
            listed: Cell::new(None),
            pending: RefCell::new(None),
            noted: RefCell::default(),
        };
        let data = window.global::<ToolsData<'_>>();
        data.set_boxes(ModelRc::from(Rc::clone(&tools.boxes)));
        data.set_signs(ModelRc::from(
            Rc::clone(&tools.signs) as Rc<dyn slint::Model<Data = _>>
        ));
        tools
    }

    /// Hands the texts over, for the next window. A paste that has not come is
    /// dropped: it was for this one.
    pub(super) fn keep(&self) -> Kept {
        self.pending.take();
        self.page.borrow_mut().keep()
    }

    /// The windows speak another language now.
    pub(super) fn reword(&self) -> Changed {
        self.page.borrow_mut().reword()
    }

    /// Scrolls the list one step.
    fn scroll(&self, window: &MainWindow, step: Step) {
        let (rows, screens) = match step {
            Step::Up => (-1, 0),
            Step::Down => (1, 0),
            Step::PageUp => (0, -1),
            Step::PageDown => (0, 1),
            Step::First => (0, -ALL_SCREENS),
            Step::Last => (0, ALL_SCREENS),
            Step::In | Step::Out => return,
        };
        let data = window.global::<ToolsData<'_>>();
        data.set_scrolled(Scrolled {
            rows,
            screens,
            turn: data.get_scrolled().turn.wrapping_add(1),
        });
    }
}

/// Puts the keyboard in a box.
fn to_box(window: &MainWindow, at: usize) {
    window.global::<ToolsData<'_>>().set_wanted(row(Some(at)));
}

impl Shown for Tools {
    fn draw(&self, window: &MainWindow, side: &Side, changed: Changed) {
        let page = self.page.borrow();
        let list = page.list();
        if changed.list {
            side.draw(
                window,
                Listed {
                    lines: &page.lines(),
                    query: list.query(),
                    found: list.found(),
                    nothing: "",
                },
            );
        }
        if changed.page {
            window.set_head(head(page.head()));
        }
        if changed.anything() {
            mark(window, list.chosen_row(), list.cursor_row());
            put(
                &self.boxes,
                page.boxes().into_iter().map(tool_box).collect(),
            );
            let judged = page.judged();
            let data = window.global::<ToolsData<'_>>();
            data.set_comparing(page.tool() == Tool::Compare);
            data.set_same(judged.is_some_and(|judged| judged.same));
            data.set_verdict(
                judged
                    .map(|judged| judged.sentence)
                    .unwrap_or_default()
                    .into(),
            );
            data.set_nothing(page.nothing().into());
            let of = Some((page.tool(), page.edits()));
            let before = self.listed.replace(of);
            if before != of {
                self.signs.changed();
            }
            if before.map(|(tool, _)| tool) != Some(page.tool()) {
                self.scroll(window, Step::First);
            }
        }
    }

    fn look_there(&self, window: &MainWindow) {
        look_at(window, self.page.borrow().list().at(), None);
    }

    fn in_list(&self, window: &MainWindow) -> bool {
        window.get_keys_free() && window.global::<ToolsData<'_>>().get_wanted() < 0
    }

    /// The window took the keyboard, and with it the arrows.
    fn to_list(&self) -> Changed {
        Changed::NOTHING
    }

    /// The next thing anybody does with a tool is to give it a text.
    fn start(&self, window: &MainWindow) {
        to_box(window, 0);
    }

    fn has_lines(&self) -> bool {
        true
    }

    fn press(&self, press: KeyPress<'_>) -> (bool, Changed) {
        self.page.borrow_mut().press(press)
    }

    fn wipe(&self) -> bool {
        self.page.borrow_mut().wipe()
    }

    fn step(&self, window: &MainWindow, step: Step) -> Changed {
        if !self.in_list(window) {
            self.scroll(window, step);
            return Changed::NOTHING;
        }
        let mut page = self.page.borrow_mut();
        if step == Step::In && page.list().cursor_row().is_none() && page.list().at().is_some() {
            self.start(window);
            return Changed::NOTHING;
        }
        page.step(step)
    }

    /// Enter in the list goes to the box of the tool. In a box it is a new line,
    /// which the box took already.
    fn enter(&self, window: &MainWindow) -> Came {
        if !self.in_list(window) {
            return Came::Stayed(Changed::NOTHING);
        }
        let entered = self.page.borrow_mut().enter();
        Came::Stayed(entered.unwrap_or_else(|| {
            self.start(window);
            Changed::NOTHING
        }))
    }

    fn pick(&self, window: &MainWindow, row: usize) -> Changed {
        let mut page = self.page.borrow_mut();
        let changed = page.pick(row);
        if page.list().cursor_row().is_none() {
            self.start(window);
        }
        changed
    }

    /// The shortcuts have nothing to do with a tool.
    fn told(&self, _: &InUseNow) -> Changed {
        Changed::NOTHING
    }
}

impl Open {
    /// A key press in a box. The answer says whether the box took it.
    pub(super) fn box_press(self: &Rc<Self>, at: usize, press: KeyPress<'_>) -> bool {
        let tools = self.tools();
        let Some(into) = tools.box_at(at) else {
            return false;
        };
        match keys::meaning(press) {
            Meaning::Type(text) => {
                let typed = tools.page.borrow_mut().typed(into, text);
                self.went_in(typed, &PasteNote::Full { most: BOX_LIMIT });
            }
            Meaning::EraseLast => {
                let erased = tools.page.borrow_mut().erase_last(into);
                self.text_is(erased);
            }
            Meaning::Paste => self.paste(at),
            Meaning::NextTool => self.other_tool(ToolsPage::next_tool),
            Meaning::PreviousTool => self.other_tool(ToolsPage::previous_tool),
            // Only from a box to the next one, past the buttons between them:
            // two texts to compare are pasted one after the other. Every other
            // Tab is the toolkit's own, so no button is out of reach.
            Meaning::NextBox if tools.box_at(at + 1).is_some() => to_box(&self.window, at + 1),
            Meaning::NextBox | Meaning::NotOurs => return false,
        }
        true
    }

    /// The next tool or the one before it, ready for its text.
    fn other_tool(&self, turn: fn(&mut ToolsPage) -> Changed) {
        let changed = turn(&mut self.tools().page.borrow_mut());
        to_box(&self.window, 0);
        self.moved(changed);
    }

    /// The Clear button of a box, which then waits for the next text.
    pub(super) fn clear_box(&self, at: usize) {
        let tools = self.tools();
        if let Some(of) = tools.box_at(at) {
            let cleared = tools.page.borrow_mut().clear(of);
            self.text_is(cleared);
            to_box(&self.window, at);
        }
    }

    /// A text changed: what is said of it is drawn again, and a sentence about
    /// the text before goes.
    fn text_is(&self, changed: Changed) {
        if !changed.anything() {
            return;
        }
        let noted = self.tools().noted.take();
        if !noted.is_empty() && self.window.get_said() == noted.as_str() {
            self.say("", SaidKind::Info);
        }
        self.draw(changed);
    }

    /// What went into a box, or `why` nothing did.
    fn went_in(&self, came: Result<Changed, Full>, why: &PasteNote<'_>) {
        match came {
            Ok(changed) => self.text_is(changed),
            Err(Full) => self.note(why),
        }
    }

    /// Says what a paste came to.
    fn note(&self, note: &PasteNote<'_>) {
        let line = i18n::paste_note(note);
        let kind = match note {
            PasteNote::Reading => SaidKind::Info,
            PasteNote::Failed { .. } | PasteNote::Stopped => SaidKind::Bad,
            _ => SaidKind::Warn,
        };
        self.say(&line, kind);
        *self.tools().noted.borrow_mut() = line;
    }

    /// Paste, by key or button: the clipboard's text at the end of the box, which
    /// has the keyboard then.
    pub(super) fn paste(self: &Rc<Self>, at: usize) {
        let tools = self.tools();
        let Some(into) = tools.box_at(at) else {
            return;
        };
        to_box(&self.window, at);
        if tools.pending.borrow().is_some() {
            return;
        }
        let room = tools.page.borrow().room(into);
        if room == 0 {
            self.note(&PasteNote::Full { most: BOX_LIMIT });
            return;
        }
        let reading = paste::begin(Arc::clone(&self.main.wiring.clipboard), room);
        let came = reading.wait(self.main.paste_wait.get());
        if came == paste::Came::NotYet {
            tools.pending.replace(Some(Pending { reading, into }));
            self.note(&PasteNote::Reading);
            self.look_for_paste(POLL);
        } else {
            self.pasted(into, came);
        }
    }

    /// Takes the paste once it is read, while the window still waits for it -
    /// and looks less and less often: a program that never hands its text over
    /// must not keep the processor awake.
    fn look_for_paste(self: &Rc<Self>, wait: Duration) {
        slint::Timer::single_shot(
            wait,
            on(self, move |open| {
                let pending = &open.tools().pending;
                let came = match &*pending.borrow() {
                    Some(pending) => (pending.reading.wait(Duration::ZERO), pending.into),
                    None => return,
                };
                match came {
                    (paste::Came::NotYet, _) => open.look_for_paste((wait * 2).min(SELDOM)),
                    (came, into) => {
                        pending.take();
                        open.pasted(into, came);
                    }
                }
            }),
        );
    }

    /// What a read of the clipboard brought, into the box or into a sentence.
    fn pasted(&self, into: BoxId, came: paste::Came) {
        let most = BOX_LIMIT;
        let note = match came {
            paste::Came::Read(Ok(items)) if !items.is_empty() => {
                let pasted = self.tools().page.borrow_mut().pasted(into, items);
                // Full only when a person typed while the paste was read.
                self.went_in(pasted, &PasteNote::TooLong { most });
                return;
            }
            paste::Came::Read(Ok(_) | Err(PasteError::NoText)) => PasteNote::NoText,
            paste::Came::Read(Err(PasteError::TooLong)) => PasteNote::TooLong { most },
            paste::Came::Read(Err(PasteError::Busy)) => PasteNote::Busy,
            paste::Came::Read(Err(PasteError::NotUtf8)) => PasteNote::NotUtf8,
            paste::Came::Read(Err(PasteError::Failed { detail })) => {
                self.note(&PasteNote::Failed { detail: &detail });
                return;
            }
            paste::Came::NotYet => PasteNote::Reading,
            paste::Came::Lost => PasteNote::Stopped,
        };
        self.note(&note);
    }
}

impl Tools {
    fn box_at(&self, at: usize) -> Option<BoxId> {
        self.page.borrow().box_at(at)
    }
}

fn tool_box(of: BoxView) -> ToolBox {
    let said = of.counted.unwrap_or_default();
    let count = |count: usize| count.to_string().into();
    ToolBox {
        name: of.name.into(),
        marked: of.coded.into(),
        plain: of.plain.into(),
        left_out: of.left_out.into(),
        characters: count(said.characters),
        code_points: count(said.code_points),
        bytes: count(said.bytes),
        units: count(said.utf16_units),
        hard_to_see: said.hard_to_see.into(),
        normalization: said.normalization.into(),
        next: of.next,
    }
}
