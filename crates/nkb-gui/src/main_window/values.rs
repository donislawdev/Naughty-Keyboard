//! The page of the packs and their values on the main window: what
//! `values_page` decided, moved into what the view draws, and what a click on it
//! asks the worker for. Nothing is decided here.

use std::cell::RefCell;
use std::rc::Rc;

use nkb_adapters::i18n;
use nkb_adapters::page::{Changed, Step};
use nkb_adapters::query::KeyPress;
use nkb_adapters::values_page::{self, Entered, Library, Now, ValuesPage};
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::identity::ValueKey;
use slint::{ComponentHandle as _, ModelRc, VecModel};

use super::pages::{Came, Listed, Shown, Side, head, look_at, mark, row};
use crate::live::{Command, InUseNow};
use crate::look::{Detail, MainWindow, SignLine, ValueLine, ValuesData};
use crate::rows::put;

/// The page, and its rows, kept between changes so that only what is new is made.
pub struct Values {
    page: RefCell<ValuesPage>,
    values: Rc<VecModel<ValueLine>>,
    signs: Rc<VecModel<SignLine>>,
}

impl Values {
    /// Gives the window the rows of `page`, none of them drawn yet.
    #[must_use]
    pub fn on(window: &MainWindow, page: ValuesPage) -> Self {
        let values = Self {
            page: RefCell::new(page),
            values: Rc::default(),
            signs: Rc::default(),
        };
        let data = window.global::<ValuesData<'_>>();
        data.set_values(ModelRc::from(Rc::clone(&values.values)));
        data.set_signs(ModelRc::from(Rc::clone(&values.signs)));
        values
    }

    /// The packs were read again.
    pub(super) fn read_again(&self, library: Library, reworded: bool) -> Changed {
        self.page.borrow_mut().read_again(library, reworded)
    }

    /// What the catalogue could not read, in words, or nothing.
    pub(super) fn left_out(&self) -> String {
        self.page.borrow().notes().join(" ")
    }

    /// A click on a value of the pack that is shown.
    pub(super) fn pick_value(&self, row: usize) -> Changed {
        self.page.borrow_mut().pick_value(row)
    }

    /// What the button under the value asks the worker for.
    pub(super) fn type_next(&self) -> Option<Command> {
        self.page.borrow().shown_key().map(choose)
    }

    /// What the Copy button asks the worker for.
    pub(super) fn copy(&self) -> Option<Command> {
        let shown = self.page.borrow().shown_value()?;
        Some(Command::CopyShown(Box::new(shown)))
    }
}

fn choose(key: ValueKey) -> Command {
    Command::ChooseValue {
        pack: key.pack,
        value: key.value,
    }
}

/// The page's own words for what the worker published.
pub(super) fn now_of(now: &InUseNow) -> Now {
    Now {
        pack: now.pack.clone(),
        next: now.next.clone(),
        recent: now.recent.clone(),
        keys: now.keys_of(HotkeyAction::NextValue).map(i18n::chord),
        made: now.made.is_some(),
    }
}

impl Shown for Values {
    fn draw(&self, window: &MainWindow, side: &Side, changed: Changed) {
        let page = self.page.borrow();
        if changed.list {
            side.draw(
                window,
                Listed {
                    lines: &page.lines(),
                    query: page.query(),
                    found: page.found(),
                    nothing: page.nothing(),
                },
            );
        }
        if changed.page {
            window.set_head(head(page.head()));
            let lines = page.values().into_iter().map(value_line);
            put(&self.values, lines.collect());
        }
        if changed.anything() {
            mark(window, page.shown_row(), page.cursor_row());
            let data = window.global::<ValuesData<'_>>();
            data.set_value(row(page.value()));
            data.set_next_value(row(page.next_value()));
            data.set_in_values(page.in_values());
            data.set_detail(detail(page.detail()));
            put(&self.signs, page.signs().into_iter().map(sign).collect());
        }
    }

    fn look_there(&self, window: &MainWindow) {
        let page = self.page.borrow();
        look_at(window, page.at().or_else(|| page.shown_row()), page.value());
    }

    fn in_list(&self, _: &MainWindow) -> bool {
        !self.page.borrow().in_values()
    }

    fn to_list(&self) -> Changed {
        let mut page = self.page.borrow_mut();
        if page.in_values() {
            page.step(Step::Out)
        } else {
            Changed::NOTHING
        }
    }

    fn has_lines(&self) -> bool {
        false
    }

    fn press(&self, press: KeyPress<'_>) -> (bool, Changed) {
        self.page.borrow_mut().press(press)
    }

    fn wipe(&self) -> bool {
        self.page.borrow_mut().wipe()
    }

    fn step(&self, _: &MainWindow, step: Step) -> Changed {
        self.page.borrow_mut().step(step)
    }

    fn enter(&self, _: &MainWindow) -> Came {
        match self.page.borrow_mut().enter() {
            Entered::Stayed(changed) => Came::Stayed(changed),
            Entered::Use(key) => Came::Use(choose(key)),
        }
    }

    fn pick(&self, window: &MainWindow, row: usize) -> Changed {
        let mut page = self.page.borrow_mut();
        let changed = page.pick(row);
        // Where the list gave way to the page, the arrows are for the page.
        if window.get_one_column() && !page.in_values() {
            changed.and(page.step(Step::In))
        } else {
            changed
        }
    }

    fn told(&self, now: &InUseNow) -> Changed {
        self.page.borrow_mut().told(now_of(now))
    }
}

fn value_line(line: values_page::ValueLine) -> ValueLine {
    ValueLine {
        name: line.name.into(),
        preview: line.preview.into(),
        marked: line.marked.into(),
    }
}

fn sign(sign: values_page::Sign) -> SignLine {
    SignLine {
        shown: sign.shown.into(),
        code: sign.code.into(),
        name: sign.name.into(),
        unseen: sign.unseen,
        ..SignLine::default()
    }
}

fn detail(detail: values_page::Detail) -> Detail {
    Detail {
        name: detail.name.into(),
        half: detail.half.into(),
        preview: detail.preview.into(),
        left_out: detail.left_out.into(),
        not_drawn: detail.not_drawn.into(),
        characters: detail.characters.into(),
        code_points: detail.code_points.into(),
        bytes: detail.bytes.into(),
        has_unseen: detail.has_unseen,
        looks: detail.looks.into(),
        breaks: detail.breaks.into(),
        expects: detail.expects.into(),
        next: detail.next,
        how: detail.how.into(),
        next_now: detail.next_now.into(),
        others: detail.others.into(),
    }
}
