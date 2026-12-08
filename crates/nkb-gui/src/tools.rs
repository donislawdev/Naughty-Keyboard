//! The Tools window on the main thread (`D207`): the inspector of a text (A1)
//! and the comparison of two (A2), opened by the Tools link in the palette's
//! header.
//!
//! # It stays open when the tester goes elsewhere
//!
//! A text to inspect is usually copied in another application and pasted
//! here, so this window does not close when another one is clicked - the pack
//! folders window's way (`D175`), not the value window's (`OBS-147`). It
//! remembers that the tester went elsewhere, so closing it then hands the
//! keyboard to nobody. Unlike the folders window it does not stand on top:
//! it waits behind the application the text comes from, and the Tools link
//! brings it back.
//!
//! # What is decided where
//!
//! What a key means and what a box holds are `tool_text`'s, what the window
//! shows of the boxes is `tool_view`'s, every word is `nkb-adapters::i18n`'s,
//! and the clipboard is read in `tools/paste.rs`, the one place that reads it.
//! This module moves their answers onto the window.
//!
//! # Made at the first opening
//!
//! Like About and the folders window (`on_request::Later`): a window holds a
//! graphics context from the moment it is made (R23), and a tester who never
//! opens this one should not pay for it.

mod paste;
mod shown;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use nkb_adapters::i18n::{self, Environment, PasteNote};
use nkb_app::Tool;
use nkb_app::ports::{ClipboardReader, PasteError};
use nkb_core::inspect::Item;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::ToolsWindow;
use crate::clipboard::SystemClipboardReader;
use crate::focus::{HANDLE_WAIT, POLL, window_handle};
use crate::on_request::{self, Later, Ready, Requested};
use crate::packs::{Keyboard, SystemKeyboard, build_before_the_loop, forget_held_modifiers};
use crate::tool_text::{BOX_LIMIT, Meaning, Scroll, ToolText};
use crate::tool_view::{ListRow, compare_view, inspect_facts, inspect_rows};
use nkb_adapters::query::KeyPress;
use paste::{Came, PASTE_WAIT, Reading};
use shown::{box_text, count, facts, hints, label, list};

/// One box of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxId {
    /// The inspector's.
    Inspect,
    /// The comparison's two.
    First,
    Second,
}

/// The part of a list the view shows: from which row, and how many.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct InView {
    first: usize,
    many: usize,
}

/// A paste whose read is still under way, and the box it goes into.
struct Pending {
    reading: Reading,
    into: BoxId,
}

/// The Tools window and what its boxes hold.
pub struct Tools {
    window: ToolsWindow,
    open: Cell<bool>,
    /// The tester went to another window while this one stood open.
    away: Cell<bool>,
    tool: Cell<Tool>,
    inspect: RefCell<ToolText>,
    first: RefCell<ToolText>,
    second: RefCell<ToolText>,
    /// The box of the comparison the keyboard goes to.
    compare_box: Cell<BoxId>,
    /// Counted up to ask the view to give a box the keyboard.
    focus_asked: Cell<i32>,
    inspect_view: Cell<InView>,
    compare_view: Cell<InView>,
    /// The rows of the changes, made whole when a text changes.
    compare_rows: RefCell<Vec<ListRow>>,
    notes: RefCell<Vec<String>>,
    keyboard: Box<dyn Keyboard>,
    reader: Arc<dyn ClipboardReader>,
    pending: RefCell<Option<Pending>>,
    paste_wait: Cell<Duration>,
    /// Puts a line in the palette's message band.
    say: Box<dyn Fn(String)>,
}

impl Tools {
    /// The window, labelled and wired, with empty boxes, not yet shown.
    #[must_use]
    pub fn new(
        window: ToolsWindow,
        keyboard: Box<dyn Keyboard>,
        reader: Arc<dyn ClipboardReader>,
        say: Box<dyn Fn(String)>,
    ) -> Rc<Self> {
        label(&window);
        build_before_the_loop(window.window());
        let tools = Rc::new(Self {
            window,
            open: Cell::new(false),
            away: Cell::new(false),
            tool: Cell::new(Tool::Inspect),
            inspect: RefCell::default(),
            first: RefCell::default(),
            second: RefCell::default(),
            compare_box: Cell::new(BoxId::First),
            focus_asked: Cell::new(0),
            inspect_view: Cell::default(),
            compare_view: Cell::default(),
            compare_rows: RefCell::default(),
            notes: RefCell::default(),
            keyboard,
            reader,
            pending: RefCell::new(None),
            paste_wait: Cell::new(PASTE_WAIT),
            say,
        });
        wire(&tools);
        tools.choose(Tool::Inspect);
        for of in [BoxId::Inspect, BoxId::First, BoxId::Second] {
            tools.changed(of);
        }
        tools
    }

    /// The window as the palette has it: made at its first opening, with the
    /// system's keyboard and clipboard, and kept from then on.
    #[must_use]
    pub fn later(say: Box<dyn Fn(String)>) -> Rc<Later<Self>> {
        Later::new(say, |say| {
            Ok(Self::new(
                ToolsWindow::new()?,
                Box::new(SystemKeyboard::default()),
                Arc::new(SystemClipboardReader),
                say,
            ))
        })
    }

    /// Whether the window is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// The window, for a test that reads what it shows.
    #[must_use]
    pub fn window(&self) -> &ToolsWindow {
        &self.window
    }

    /// Makes a paste wait `wait` for the clipboard instead of `PASTE_WAIT` (100 ms) -
    /// for a test, whose build may be slower than the wait.
    pub fn set_paste_wait(&self, wait: Duration) {
        self.paste_wait.set(wait);
    }

    /// What a box holds, for a test.
    #[must_use]
    pub fn items(&self, of: BoxId) -> Vec<Item> {
        self.text(of).borrow().items().to_vec()
    }

    /// Opens the window with the keyboard in its box, or brings it back. The
    /// boxes keep what they held: the window was closed, not emptied.
    pub fn open(self: &Rc<Self>) {
        if !self.is_open() {
            self.keyboard.remember();
            self.notes.borrow_mut().clear();
            self.show_notes();
            self.away.set(false);
        }
        if let Err(error) = on_request::bring_up(self.window.window()) {
            self.open.set(false);
            (self.say)(i18n::startup_failure(
                i18n::Startup::WindowFailed,
                &error.to_string(),
            ));
            return;
        }
        self.open.set(true);
        self.focus_box();
        self.take_keyboard(Instant::now());
    }

    /// Hands the keyboard back - only when it is still here - and hides the
    /// window, in that order, for the reason `Packs::close` gives. A paste
    /// still under way is dropped: it was for this opening.
    pub fn close(&self) {
        self.pending.borrow_mut().take();
        if self.open.replace(false)
            && !self.away.get()
            && let Err(reason) = self.keyboard.give_back(window_handle(self.window.window()))
        {
            (self.say)(i18n::environment(Environment::FocusNotReturned, &reason));
        }
        let _ = self.window.hide();
    }

    fn take_keyboard(self: &Rc<Self>, started: Instant) {
        let handle = window_handle(self.window.window());
        if handle.is_none() && started.elapsed() < HANDLE_WAIT {
            let weak = Rc::downgrade(self);
            slint::Timer::single_shot(POLL, move || {
                if let Some(tools) = weak.upgrade()
                    && tools.is_open()
                {
                    tools.take_keyboard(started);
                }
            });
            return;
        }
        if let Err(reason) = self.keyboard.take(handle) {
            (self.say)(i18n::environment(Environment::ToolsFocusNotTaken, &reason));
        }
    }

    fn text(&self, of: BoxId) -> &RefCell<ToolText> {
        match of {
            BoxId::Inspect => &self.inspect,
            BoxId::First => &self.first,
            BoxId::Second => &self.second,
        }
    }

    /// Shows `tool`, with the keyboard in its box and its keys in the footer.
    pub fn choose(&self, tool: Tool) {
        self.tool.set(tool);
        self.window
            .set_tool(i32::try_from(tool.index()).unwrap_or_default());
        self.window.set_hints(hints(tool));
        self.focus_box();
    }

    /// Asks the view to give the keyboard to the box in use.
    fn focus_box(&self) {
        let asked = self.focus_asked.get().wrapping_add(1);
        self.focus_asked.set(asked);
        match self.tool.get() {
            Tool::Inspect => self.window.set_inspect_focus(asked),
            Tool::Compare => {
                let second = self.compare_box.get() == BoxId::Second;
                self.window.set_compare_focus_box(i32::from(second));
                self.window.set_compare_focus(asked);
            }
        }
    }

    /// A key pressed in a box: whether it was the window's.
    pub fn pressed(self: &Rc<Self>, into: BoxId, press: KeyPress<'_>) -> bool {
        if into != BoxId::Inspect {
            self.compare_box.set(into);
        }
        match crate::tool_text::meaning(press) {
            Meaning::Type(text) => {
                let typed = self.text(into).borrow_mut().type_text(text);
                match typed {
                    Ok(()) => self.changed(into),
                    Err(_) => self.tell(&PasteNote::Full { most: BOX_LIMIT }),
                }
            }
            Meaning::EraseLast => {
                if self.text(into).borrow_mut().erase_last() {
                    self.changed(into);
                }
            }
            Meaning::Paste => self.paste(into),
            Meaning::Close => self.close(),
            Meaning::NextTool => self.choose(self.tool.get().next()),
            Meaning::PreviousTool => self.choose(self.tool.get().previous()),
            Meaning::OtherBox => self.other_box(into),
            Meaning::Scroll(scroll) => self.scroll(scroll),
            Meaning::NotOurs => return false,
        }
        true
    }

    /// Tab: the comparison's other box takes the keyboard. The inspector has
    /// one box, and Tab stays in it.
    fn other_box(&self, from: BoxId) {
        let to = match from {
            BoxId::Inspect => return,
            BoxId::First => BoxId::Second,
            BoxId::Second => BoxId::First,
        };
        self.compare_box.set(to);
        self.focus_box();
    }

    /// Moves the list of the tool in view. A page is the rows in view less
    /// one, so the last row of a page is the first of the next.
    fn scroll(&self, scroll: Scroll) {
        let (view, whole) = match self.tool.get() {
            Tool::Inspect => (self.inspect_view.get(), self.inspect.borrow().items().len()),
            Tool::Compare => (self.compare_view.get(), self.compare_rows.borrow().len()),
        };
        let page = view.many.saturating_sub(2).max(1) as f32;
        let whole = whole as f32;
        let rows = match scroll {
            Scroll::Up => -1.0,
            Scroll::Down => 1.0,
            Scroll::PageUp => -page,
            Scroll::PageDown => page,
            Scroll::Top => -whole,
            Scroll::Bottom => whole,
        };
        match self.tool.get() {
            Tool::Inspect => self.window.invoke_scroll_inspect(rows),
            Tool::Compare => self.window.invoke_scroll_compare(rows),
        }
    }

    /// Paste, by key or button: the clipboard's text at the end of the box.
    pub fn paste(self: &Rc<Self>, into: BoxId) {
        if self.pending.borrow().is_some() {
            return;
        }
        let room = self.text(into).borrow().room();
        if room == 0 {
            self.tell(&PasteNote::Full { most: BOX_LIMIT });
            return;
        }
        let reading = paste::begin(Arc::clone(&self.reader), room);
        match reading.wait(self.paste_wait.get()) {
            Came::Read(read) => self.pasted(into, read),
            Came::Lost => self.tell(&PasteNote::Stopped),
            Came::NotYet => {
                *self.pending.borrow_mut() = Some(Pending { reading, into });
                self.tell(&PasteNote::Reading);
                self.wait_for_paste();
            }
        }
    }

    /// Takes the paste once it is read, while the window still waits for it.
    fn wait_for_paste(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        slint::Timer::single_shot(POLL, move || {
            let Some(tools) = weak.upgrade() else {
                return;
            };
            let came = match &*tools.pending.borrow() {
                Some(pending) => (pending.reading.wait(Duration::ZERO), pending.into),
                None => return,
            };
            match came {
                (Came::NotYet, _) => tools.wait_for_paste(),
                (Came::Read(read), into) => {
                    tools.pending.borrow_mut().take();
                    tools.pasted(into, read);
                }
                (Came::Lost, _) => {
                    tools.pending.borrow_mut().take();
                    tools.tell(&PasteNote::Stopped);
                }
            }
        });
    }

    /// What a read of the clipboard brought, into the box or into a note.
    fn pasted(&self, into: BoxId, read: Result<Vec<Item>, PasteError>) {
        let note = match read {
            Ok(items) if items.is_empty() => PasteNote::NoText,
            Ok(items) => {
                let appended = self.text(into).borrow_mut().append(items);
                if appended.is_ok() {
                    self.changed(into);
                    return;
                }
                // The tester typed while the paste was read.
                PasteNote::TooLong { most: BOX_LIMIT }
            }
            Err(PasteError::NoText) => PasteNote::NoText,
            Err(PasteError::TooLong) => PasteNote::TooLong { most: BOX_LIMIT },
            Err(PasteError::Busy) => PasteNote::Busy,
            Err(PasteError::NotUtf8) => PasteNote::NotUtf8,
            Err(PasteError::Failed { detail }) => {
                self.tell(&PasteNote::Failed { detail: &detail });
                return;
            }
        };
        self.tell(&note);
    }

    /// Clear: the box is emptied.
    pub fn clear(&self, of: BoxId) {
        if self.text(of).borrow_mut().clear() {
            self.changed(of);
        }
        if of != BoxId::Inspect {
            self.compare_box.set(of);
        }
        self.focus_box();
    }

    /// One line in the status line, in place of the last.
    fn tell(&self, note: &PasteNote<'_>) {
        *self.notes.borrow_mut() = vec![i18n::paste_note(note)];
        self.show_notes();
    }

    fn show_notes(&self) {
        let notes: Vec<SharedString> = self.notes.borrow().iter().map(SharedString::from).collect();
        self.window.set_notes(ModelRc::new(VecModel::from(notes)));
    }

    /// A box changed: what it shows, and what its tool says of it. The note of
    /// the last paste goes, since it was about the text before.
    fn changed(&self, of: BoxId) {
        if !self.notes.borrow().is_empty() {
            self.notes.borrow_mut().clear();
            self.show_notes();
        }
        let text = box_text(&self.text(of).borrow());
        match of {
            BoxId::Inspect => {
                self.window.set_inspect_text(text);
                let inspect = self.inspect.borrow();
                self.window
                    .set_inspect_facts(facts(inspect_facts(inspect.items())));
                self.window.set_inspect_count(count(inspect.items().len()));
                drop(inspect);
                self.show_inspect_rows();
            }
            BoxId::First | BoxId::Second => {
                if of == BoxId::First {
                    self.window.set_first_text(text);
                } else {
                    self.window.set_second_text(text);
                }
                self.show_comparison();
            }
        }
    }

    fn show_inspect_rows(&self) {
        let view = self.inspect_view.get();
        let rows = inspect_rows(self.inspect.borrow().items(), view.first, view.many);
        self.window.set_inspect_first(count(view.first));
        self.window.set_inspect_rows(list(&rows));
    }

    fn show_comparison(&self) {
        let shown = compare_view(self.first.borrow().items(), self.second.borrow().items());
        self.window.set_compare_facts(facts(shown.facts));
        self.window.set_has_verdict(shown.verdict.is_some());
        self.window
            .set_identical(shown.verdict == Some(nkb_core::compare::Verdict::Identical));
        self.window.set_verdict(
            shown
                .verdict
                .map(i18n::verdict_pill)
                .unwrap_or_default()
                .into(),
        );
        self.window.set_verdict_sentence(shown.sentence.into());
        self.window.set_compare_empty(shown.empty.into());
        self.window.set_compare_count(count(shown.rows.len()));
        *self.compare_rows.borrow_mut() = shown.rows;
        self.show_compare_rows();
    }

    fn show_compare_rows(&self) {
        let view = self.compare_view.get();
        let rows = self.compare_rows.borrow();
        let from = view.first.min(rows.len());
        let to = from.saturating_add(view.many).min(rows.len());
        self.window.set_compare_first(count(from));
        self.window.set_compare_rows(list(&rows[from..to]));
    }

    /// The view of a list moved or changed size: `top` rows down, `fit` rows
    /// tall, both in rows and maybe fractions.
    fn viewed(&self, tool: Tool, top: f32, fit: f32) {
        let first = top.max(0.0).floor();
        let view = InView {
            first: first as usize,
            many: (top.max(0.0) - first + fit.max(0.0)).ceil() as usize + 1,
        };
        match tool {
            Tool::Inspect if self.inspect_view.replace(view) != view => {
                self.show_inspect_rows();
            }
            Tool::Compare if self.compare_view.replace(view) != view => {
                self.show_compare_rows();
            }
            Tool::Inspect | Tool::Compare => {}
        }
    }
}

/// The callbacks of the window.
fn wire(tools: &Rc<Tools>) {
    let window = &tools.window;
    let on = |then: fn(&Rc<Tools>)| {
        let weak = Rc::downgrade(tools);
        move || {
            if let Some(tools) = weak.upgrade() {
                then(&tools);
            }
        }
    };
    let press = |into: BoxId| {
        let weak = Rc::downgrade(tools);
        move |text: SharedString, control: bool, alt: bool, _shift: bool, meta: bool| {
            let press = KeyPress {
                text: text.as_str(),
                control,
                alt,
                meta,
            };
            weak.upgrade()
                .is_some_and(|tools| tools.pressed(into, press))
        }
    };
    window.on_inspect_pressed(press(BoxId::Inspect));
    window.on_first_pressed(press(BoxId::First));
    window.on_second_pressed(press(BoxId::Second));
    window.on_inspect_paste(on(|tools| tools.paste(BoxId::Inspect)));
    window.on_first_paste(on(|tools| tools.paste(BoxId::First)));
    window.on_second_paste(on(|tools| tools.paste(BoxId::Second)));
    window.on_inspect_clear(on(|tools| tools.clear(BoxId::Inspect)));
    window.on_first_clear(on(|tools| tools.clear(BoxId::First)));
    window.on_second_clear(on(|tools| tools.clear(BoxId::Second)));
    window.on_deactivated(on(|tools| tools.away.set(true)));
    window.on_activated(on(|tools| {
        tools.away.set(false);
        forget_held_modifiers(tools.window.window());
    }));
    let weak = Rc::downgrade(tools);
    window.on_chosen(move |index| {
        if let Some(tools) = weak.upgrade()
            && let Some(tool) = usize::try_from(index).ok().and_then(Tool::at)
        {
            tools.choose(tool);
        }
    });
    for tool in Tool::ALL {
        let weak = Rc::downgrade(tools);
        let viewed = move |top: f32, fit: f32| {
            if let Some(tools) = weak.upgrade() {
                tools.viewed(tool, top, fit);
            }
        };
        match tool {
            Tool::Inspect => window.on_inspect_viewed(viewed),
            Tool::Compare => window.on_compare_viewed(viewed),
        }
    }
    let weak = Rc::downgrade(tools);
    window.window().on_close_requested(move || {
        if let Some(tools) = weak.upgrade() {
            tools.close();
        }
        // Hidden already, after the keyboard went back - see `close`.
        slint::CloseRequestResponse::KeepWindowShown
    });
}

impl on_request::InTheWay for Tools {
    /// It stays when the tester goes elsewhere (the module header): it holds
    /// the keyboard only while they are still here.
    fn at_a_send(&self) -> on_request::AtASend {
        if !self.open.get() {
            on_request::AtASend::Closed
        } else if self.away.get() {
            on_request::AtASend::Away
        } else {
            on_request::AtASend::Holds
        }
    }
    fn close(&self) {
        Self::close(self);
    }
}

impl Requested for Tools {
    fn open(self: &Rc<Self>) {
        Self::open(self);
    }
    fn close(&self) {
        Self::close(self);
    }
    fn when_ready(self: &Rc<Self>, then: Ready) {
        on_request::when_backed(self, |tools| tools.window.window(), then);
    }
}
