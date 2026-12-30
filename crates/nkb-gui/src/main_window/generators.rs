//! The page of the generators on the main window: what `generators_page` decided,
//! moved into what the view draws. Nothing is decided here.
//!
//! # Where the keyboard is
//!
//! A line of the form takes the keyboard itself, so this page does not keep where
//! the arrows are, as the page of the values does: it asks the window. With the
//! keyboard in the form the arrows move the value the set starts from, and with
//! it nowhere in particular they move in the list and letters search.

use std::cell::RefCell;
use std::rc::Rc;

use nkb_adapters::generators_page::{self, GeneratorsPage, Now};
use nkb_adapters::i18n;
use nkb_adapters::page::{Changed, Step};
use nkb_adapters::query::KeyPress;
use nkb_core::hotkeys::HotkeyAction;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use super::pages::{Came, Listed, Shown, Side, head, look_at, mark, row};
use crate::live::{Command, InUseNow};
use crate::look::{FormField, GeneratorsData, MadeLine, MainWindow};
use crate::rows::put;

/// The page, and its rows, kept between changes so that only what is new is made
/// - and so that the line with the keyboard keeps it.
pub struct Generators {
    page: RefCell<GeneratorsPage>,
    fields: Rc<VecModel<FormField>>,
    made: Rc<VecModel<MadeLine>>,
}

impl Generators {
    /// Gives the window the rows of `page`, none of them drawn yet.
    #[must_use]
    pub fn on(window: &MainWindow, page: GeneratorsPage) -> Self {
        let generators = Self {
            page: RefCell::new(page),
            fields: Rc::default(),
            made: Rc::default(),
        };
        let data = window.global::<GeneratorsData<'_>>();
        data.set_fields(ModelRc::from(Rc::clone(&generators.fields)));
        data.set_made(ModelRc::from(Rc::clone(&generators.made)));
        generators
    }

    /// A key press in a line of the form.
    pub(super) fn typed(&self, field: usize, press: KeyPress<'_>) -> (bool, Changed) {
        self.page.borrow_mut().typed(field, press)
    }

    /// Another option of a choice.
    pub(super) fn choose(&self, field: usize, option: usize) -> Changed {
        self.page.borrow_mut().choose(field, option)
    }

    /// A click on a value: the set starts from it.
    pub(super) fn start_at(&self, row: usize) -> Changed {
        self.page.borrow_mut().start_at(row)
    }

    /// What the button over the values asks the worker for, while there are any.
    pub(super) fn type_these(&self) -> Option<Command> {
        let chosen = self.page.borrow().chosen()?;
        Some(Command::UseMade {
            rule: chosen.rule,
            start: chosen.start,
        })
    }

    /// The windows speak another language now.
    pub(super) fn reword(&self) -> Changed {
        self.page.borrow_mut().reword()
    }

    /// The questions of the form. A choice whose options are the same keeps them,
    /// so that an open list of them is not made again under the pointer.
    fn draw_fields(&self, fields: Vec<generators_page::Field>) {
        let fields = fields.into_iter().enumerate();
        let rows = fields.map(|(at, field)| {
            let options: Vec<SharedString> = field.options.iter().map(SharedString::from).collect();
            let kept = self
                .fields
                .row_data(at)
                .filter(|row| row.options.iter().eq(options.iter().cloned()));
            FormField {
                name: field.name.into(),
                text: field.text.into(),
                hint: field.hint.into(),
                at_fault: field.at_fault,
                options: kept
                    .map_or_else(|| ModelRc::new(VecModel::from(options)), |row| row.options),
                chosen: row(Some(field.chosen)),
                note: field.note.into(),
            }
        });
        put(&self.fields, rows.collect());
    }
}

/// Puts the keyboard in the first line of the form.
fn to_form(window: &MainWindow) {
    window.global::<GeneratorsData<'_>>().set_wanted(true);
}

/// The page's own words for what the worker published.
pub(super) fn now_of(now: &InUseNow) -> Now {
    Now {
        rule: now.made,
        next: now.next.clone().filter(|_| now.made.is_some()),
        keys: now.keys_of(HotkeyAction::NextValue).map(i18n::chord),
    }
}

impl Shown for Generators {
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
            self.draw_fields(page.fields());
            put(&self.made, page.made().into_iter().map(made_line).collect());
            let data = window.global::<GeneratorsData<'_>>();
            data.set_start(row(page.start()));
            data.set_ready(page.is_ready());
            data.set_said(page.said().into());
            data.set_aside(page.aside().into());
            data.set_what(page.column().into());
        }
    }

    fn look_there(&self, window: &MainWindow) {
        look_at(window, self.page.borrow().list().at(), None);
    }

    fn in_list(&self, window: &MainWindow) -> bool {
        let data = window.global::<GeneratorsData<'_>>();
        window.get_keys_free() && !data.get_wanted()
    }

    /// The window took the keyboard, and with it the arrows.
    fn to_list(&self) -> Changed {
        Changed::NOTHING
    }

    /// The next thing anybody does with a generator is to type the limit.
    fn start(&self, window: &MainWindow) {
        to_form(window);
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
        let mut page = self.page.borrow_mut();
        if !self.in_list(window) {
            return page.step_start(step);
        }
        if step == Step::In && page.list().cursor_row().is_none() && page.list().at().is_some() {
            to_form(window);
            return Changed::NOTHING;
        }
        page.step(step)
    }

    /// Enter in the list goes to the form, and in the form it uses what the form
    /// gives - or does nothing while it gives nothing, which the page says.
    fn enter(&self, window: &MainWindow) -> Came {
        if self.in_list(window) {
            let entered = self.page.borrow_mut().enter();
            return Came::Stayed(entered.unwrap_or_else(|| {
                to_form(window);
                Changed::NOTHING
            }));
        }
        self.type_these()
            .map_or(Came::Stayed(Changed::NOTHING), Came::Use)
    }

    /// A click on a generator goes to its form as well: the next thing anybody
    /// does with one is to type the limit.
    fn pick(&self, window: &MainWindow, row: usize) -> Changed {
        let mut page = self.page.borrow_mut();
        let changed = page.pick(row);
        if page.list().cursor_row().is_none() {
            to_form(window);
        }
        changed
    }

    fn told(&self, now: &InUseNow) -> Changed {
        self.page.borrow_mut().told(now_of(now))
    }
}

fn made_line(line: generators_page::MadeLine) -> MadeLine {
    MadeLine {
        name: line.name.into(),
        what: line.what.into(),
        side: line.side.into(),
        both: line.both.into(),
        refused: line.refused,
        next: line.next,
    }
}
