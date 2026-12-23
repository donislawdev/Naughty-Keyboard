//! The generator window on the main thread (`D178`, `D217`): opened from one of
//! the value window's first rows, filled from [`GeneratorForm`], closed with
//! the keyboard handed back.
//!
//! # The second moment the tool takes the keyboard
//!
//! The rule of a field has to be typed, and the palette refuses the keyboard
//! for the whole run (`D62`). So this is a window of its own, like the value
//! window, and it treats the keyboard the way that one does (`packs.rs` says
//! why, with the measurements): it asks for it and reads back, hands it back
//! BEFORE hiding, and a tester who goes to another window finds it closed, with
//! the keyboard left where they put it (`OBS-147`).
//!
//! The value window gives way to it once it holds the keyboard, not before -
//! `value_window.rs` says why, with the measurements.
//!
//! # One window for the three generators
//!
//! It is made once, at its first opening, and drawn afresh at every one: which
//! generator it is, its lines and its choices are part of the form
//! ([`Drawn`]). While it is open the models stay the same objects and only what
//! changed in them is set: a model put in place of another makes the lines
//! again, and the line with the keyboard would lose it at every digit.
//!
//! # What is decided here, and what is not
//!
//! What makes a rule and what the list holds are [`GeneratorForm`]'s. The
//! values become the palette's on the worker, which holds the sequence
//! ([`Command::UseMade`]). This module moves answers onto the window, and
//! nothing in it needs a screen to be tested: the keyboard is a trait, the
//! worker a channel, the palette's message band a closure.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::Instant;

use nkb_adapters::generator_form::{Choice, GeneratorForm, Opening, TypedLine, ValueLine};
use nkb_adapters::i18n::{self, Environment, GeneratorLabel, PacksLabel, Startup};
use nkb_adapters::query::{KeyPress, Pressed};
use nkb_app::Ended;
use nkb_core::boundary::Generator;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::callbacks::{on, on_frame_close, on_value};
use crate::focus::{HANDLE_WAIT, POLL, window_handle};
use crate::live::Command;
use crate::on_request::{self, Later, Ready, Requested};
use crate::packs::{Keyboard, SystemKeyboard, build_before_the_loop, forget_held_modifiers};
use crate::value_window::ValueWindow;
use crate::{FormChoice, FormLine, GeneratorWindow, HintRow, PickRow};

/// What the row chosen in the value window opens this one with: the generator,
/// and the rule to change from there (`D178`). Left there just before the
/// opening, which takes it.
pub type Asked = Rc<Cell<Option<Opening>>>;

/// What this window needs from the rest of the palette.
pub struct Wiring {
    pub commands: Sender<Command>,
    pub asked: Asked,
    /// The value window, which opens this one and gives way to it.
    pub value_window: ValueWindow,
}

/// The lines after the first and the choices, as the window draws them: the
/// same two models for as long as the window is open (the module header).
struct Drawn {
    lines: Rc<VecModel<FormLine>>,
    choices: Rc<VecModel<FormChoice>>,
}

/// The generator window and what it shows while it is open.
pub struct GeneratorView {
    window: GeneratorWindow,
    /// `Some` while the window is open. Built fresh on every opening.
    form: RefCell<Option<GeneratorForm>>,
    drawn: Drawn,
    keyboard: Box<dyn Keyboard>,
    wiring: Wiring,
    /// Puts a line in the palette's message band.
    say: Box<dyn Fn(String)>,
}

impl GeneratorView {
    /// The window, labelled and wired, not yet shown.
    #[must_use]
    pub fn new(
        window: GeneratorWindow,
        keyboard: Box<dyn Keyboard>,
        wiring: Wiring,
        say: Box<dyn Fn(String)>,
    ) -> Rc<Self> {
        label(&window);
        // After the words, which are part of what the layout measures.
        build_before_the_loop(window.window());
        let drawn = Drawn {
            lines: Rc::default(),
            choices: Rc::default(),
        };
        window.set_other_lines(ModelRc::from(Rc::clone(&drawn.lines)));
        window.set_choices(ModelRc::from(Rc::clone(&drawn.choices)));
        let view = Rc::new(Self {
            window,
            form: RefCell::new(None),
            drawn,
            keyboard,
            wiring,
            say,
        });
        wire(&view);
        view
    }

    /// The window as the palette has it: made at its first opening, with the
    /// system's keyboard, and kept from then on.
    #[must_use]
    pub fn later(wiring: Wiring, say: Box<dyn Fn(String)>) -> Rc<Later<Self>> {
        let wiring = RefCell::new(Some(wiring));
        Later::new(say, move |say| {
            let Some(wiring) = wiring.borrow_mut().take() else {
                return Err(slint::PlatformError::Other(String::from(
                    "the generator window was made twice",
                )));
            };
            Ok(Self::new(
                GeneratorWindow::new()?,
                Box::new(SystemKeyboard::default()),
                wiring,
                say,
            ))
        })
    }

    /// Whether the window is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.form.borrow().is_some()
    }

    /// The window, for a test that reads what it shows.
    #[must_use]
    pub fn window(&self) -> &GeneratorWindow {
        &self.window
    }

    /// Opens the window with the keyboard in its first line, or brings it back
    /// to the front.
    ///
    /// It opens on what the row chosen in the value window says: the rule the
    /// palette walks now, the one typed in the search, or none - nothing is
    /// remembered from one opening to the next (`D178`).
    pub fn open(self: &Rc<Self>) {
        let asked = self.wiring.asked.take();
        if !self.is_open() {
            match self.wiring.value_window.hands_over() {
                Some(lent) => self.keyboard.take_over(lent),
                None => self.keyboard.remember(),
            }
            // The row leaves an opening every time. Were there none, the window
            // opens as its first row opens it, rather than not at all.
            let form = GeneratorForm::new(asked.unwrap_or(Opening {
                generator: Generator::Length,
                rule: None,
            }));
            self.name(form.generator());
            *self.form.borrow_mut() = Some(form);
            self.show_all();
        }
        if let Err(error) = on_request::bring_up(self.window.window()) {
            *self.form.borrow_mut() = None;
            self.wiring.value_window.gives_way();
            (self.say)(i18n::startup_failure(
                Startup::WindowFailed,
                &error.to_string(),
            ));
            return;
        }
        self.window.invoke_focus_first();
        self.take_keyboard(Instant::now());
    }

    /// Hands the keyboard back, then hides the window - in that order, for the
    /// reason `Packs::close` gives.
    pub fn close(&self) {
        if self.is_open()
            && let Err(reason) = self.keyboard.give_back(window_handle(self.window.window()))
        {
            (self.say)(i18n::environment(Environment::FocusNotReturned, &reason));
        }
        let _ = self.window.hide();
        *self.form.borrow_mut() = None;
        self.wiring.value_window.gives_way();
    }

    /// The window stopped being the active one: the tester is elsewhere. It
    /// closes without handing the keyboard back, as the value window does.
    fn left(self: &Rc<Self>) {
        if !on_request::has_left(self.window.window()) {
            return;
        }
        *self.form.borrow_mut() = None;
        self.wiring.value_window.gives_way();
        on_request::hide_once_left(self, |view| !view.is_open(), |view| view.window.window());
    }

    fn take_keyboard(self: &Rc<Self>, started: Instant) {
        let handle = window_handle(self.window.window());
        if handle.is_none() && started.elapsed() < HANDLE_WAIT {
            slint::Timer::single_shot(POLL, on(self, move |view| view.look_again(started)));
            return;
        }
        self.take_with(handle);
    }

    /// The handle looked for once more - or, the window closed meanwhile, the
    /// value window gives way without it.
    fn look_again(self: &Rc<Self>, started: Instant) {
        if self.is_open() {
            self.take_keyboard(started);
        } else {
            self.wiring.value_window.gives_way();
        }
    }

    /// Takes the keyboard for `handle`, and says so when the system keeps it
    /// elsewhere - the digits would go to the application under test. Then,
    /// and not before, the value window gives way (`value_window.rs`). Public
    /// so a test with no window handle to wait for reaches the same code.
    pub fn take_with(&self, handle: Option<u64>) {
        if let Err(reason) = self.keyboard.take(handle) {
            (self.say)(i18n::environment(
                Environment::GeneratorFocusNotTaken,
                &reason,
            ));
        }
        self.wiring.value_window.gives_way();
    }

    fn with_form<T>(&self, act: impl FnOnce(&mut GeneratorForm) -> T) -> Option<T> {
        self.form.borrow_mut().as_mut().map(act)
    }

    /// One key press in the line at `line`.
    fn press(&self, line: usize, press: KeyPress<'_>) -> bool {
        let Some(pressed) = self.with_form(|form| form.press(line, press)) else {
            return false;
        };
        if pressed == Pressed::Changed {
            self.show_all();
        }
        pressed != Pressed::NotOurs
    }

    /// A change of a choice, and the list made again when it was one.
    fn change_choice(&self, change: impl FnOnce(&mut GeneratorForm) -> bool) {
        if self.with_form(change) == Some(true) {
            self.show_all();
        }
    }

    /// A move of the row the walk starts from. The rows stay as they are, and
    /// so does the list's place.
    fn move_start(&self, step: impl FnOnce(&mut GeneratorForm)) {
        if self.with_form(step).is_some() {
            self.show_selected();
        }
    }

    /// The main action: the values go to the worker, and the window closes.
    /// While what is typed makes no rule nothing happens - the button is off,
    /// and Enter must not close a window that did nothing.
    fn use_values(&self) {
        let Some(chosen) = self.with_form(|form| form.chosen()).flatten() else {
            return;
        };
        // The worker is gone only when the shortcuts died, and the palette
        // said so then. Said again, so the choice is not lost without a word.
        let command = Command::UseMade {
            rule: chosen.rule,
            start: chosen.start,
        };
        if self.wiring.commands.send(command).is_err()
            && let Some(line) = i18n::ended(Ended::ShortcutsGone)
        {
            (self.say)(line);
        }
        self.close();
    }

    /// The words that say which generator the window is.
    fn name(&self, generator: Generator) {
        self.window
            .set_window_title(i18n::generator_title(generator).into());
        self.window
            .set_heading(i18n::generator_heading(generator).into());
    }

    /// Everything the form decides: the lines, the choices, the list.
    fn show_all(&self) {
        let form = self.form.borrow();
        let Some(form) = form.as_ref() else {
            return;
        };
        let mut lines = form.typed_lines().into_iter().map(form_line);
        self.window.set_first_line(lines.next().unwrap_or_default());
        draw_into(&self.drawn.lines, lines.collect());
        draw_into(
            &self.drawn.choices,
            form.choices().iter().map(form_choice).collect(),
        );
        self.window.set_account(form.account().into());
        self.window.set_empty_text(form.empty_text().into());
        self.window.set_rows(ModelRc::new(VecModel::from(
            form.rows().iter().map(pick_row).collect::<Vec<_>>(),
        )));
        self.window.set_selected(selected(form));
        self.window.set_can_use(form.chosen().is_some());
    }

    fn show_selected(&self) {
        if let Some(form) = self.form.borrow().as_ref() {
            self.window.set_selected(selected(form));
        }
    }
}

/// Sets `rows` in `model`, which stays the same object: a row in its place is
/// changed where it stands, so the line with the keyboard keeps it (the module
/// header). Another number of rows is another generator, and makes them anew -
/// while the window is being opened, before anything in it has the keyboard.
fn draw_into<T: Clone + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    if model.row_count() != rows.len() {
        model.set_vec(rows);
        return;
    }
    for (at, row) in rows.into_iter().enumerate() {
        model.set_row_data(at, row);
    }
}

fn form_line(line: TypedLine) -> FormLine {
    FormLine {
        label: line.label.into(),
        text: line.text.into(),
        at_fault: line.at_fault,
    }
}

fn form_choice(choice: &Choice) -> FormChoice {
    let options: Vec<SharedString> = choice.options.iter().map(SharedString::from).collect();
    FormChoice {
        label: choice.label.into(),
        options: ModelRc::new(VecModel::from(options)),
        chosen: i32::try_from(choice.chosen).unwrap_or(0),
    }
}

/// The callbacks of the window.
fn wire(view: &Rc<GeneratorView>) {
    let window = &view.window;
    let owner = Rc::downgrade(view);
    window.on_pressed(move |line, text, control, alt, _shift, meta| {
        let (Some(view), Ok(line)) = (owner.upgrade(), usize::try_from(line)) else {
            return false;
        };
        view.press(
            line,
            KeyPress {
                text: text.as_str(),
                control,
                alt,
                meta,
            },
        )
    });
    let choose = on_value(view, |view, (choice, option): (i32, i32)| {
        if let (Ok(choice), Ok(option)) = (usize::try_from(choice), usize::try_from(option)) {
            view.change_choice(|form| form.choose(choice, option));
        }
    });
    window.on_chosen(move |choice, option| choose((choice, option)));
    let step = on_value(view, |view, (choice, forward): (i32, bool)| {
        if let Ok(choice) = usize::try_from(choice) {
            view.change_choice(|form| form.step(choice, forward));
        }
    });
    window.on_choice_stepped(move |choice, forward| step((choice, forward)));
    window.on_next(on(view, |view| view.move_start(GeneratorForm::next)));
    window.on_previous(on(view, |view| view.move_start(GeneratorForm::previous)));
    window.on_clicked(on_value(view, |view, row| {
        if let Ok(row) = usize::try_from(row) {
            view.move_start(|form| form.select(row));
        }
    }));
    window.on_use(on(view, |view| view.use_values()));
    window.on_cancel(on(view, |view| view.close()));
    window.on_deactivated(on(view, GeneratorView::left));
    window.on_activated(on(view, |view| {
        forget_held_modifiers(view.window.window());
    }));
    window
        .window()
        .on_close_requested(on_frame_close(view, |view| view.close()));
}

/// Every word that is the same whichever generator the window is.
fn label(window: &GeneratorWindow) {
    window.set_use_label(i18n::generator_label(GeneratorLabel::Use).into());
    window.set_use_action(i18n::generator_label(GeneratorLabel::UseAction).into());
    // The longest a pill says, so the rows are as tall as they ever get.
    window.set_pill_label(i18n::generator_label(GeneratorLabel::Depends).into());
    // The keys the value window names are named in its words, so one key has
    // one name in both windows.
    let hints: Vec<HintRow> = [
        (
            i18n::packs_label(PacksLabel::KeyEnter),
            i18n::generator_label(GeneratorLabel::Use),
        ),
        (
            i18n::packs_label(PacksLabel::KeyEscape),
            i18n::packs_label(PacksLabel::Close),
        ),
        (
            i18n::generator_label(GeneratorLabel::KeyTab),
            i18n::generator_label(GeneratorLabel::OtherField),
        ),
        (
            i18n::packs_label(PacksLabel::KeyFold),
            i18n::generator_label(GeneratorLabel::ChangeChoice),
        ),
        (
            i18n::packs_label(PacksLabel::KeyArrows),
            i18n::generator_label(GeneratorLabel::StartAt),
        ),
    ]
    .into_iter()
    .map(|(key, action)| HintRow {
        key: key.into(),
        action: action.into(),
    })
    .collect();
    window.set_hints(ModelRc::new(VecModel::from(hints)));
}

/// One value as the window draws it: the value window's row for a value - a
/// name, and at the right edge its length, or the number or the day itself,
/// where that row has what the value types - with its side of the rule as its
/// pill.
fn pick_row(line: &ValueLine) -> PickRow {
    PickRow {
        title: line.name.as_str().into(),
        detail: line.detail.as_str().into(),
        badge: line.side.into(),
        has_badge: true,
        enabled: true,
        ..PickRow::default()
    }
}

/// The row the walk starts from, or `-1` - which no row's index equals - while
/// the list is empty.
fn selected(form: &GeneratorForm) -> i32 {
    form.selected()
        .and_then(|at| i32::try_from(at).ok())
        .unwrap_or(-1)
}

impl on_request::InTheWay for GeneratorView {
    /// Open means holding the keyboard: the window closes when the tester
    /// leaves it (`OBS-147`).
    fn at_a_send(&self) -> on_request::AtASend {
        if self.is_open() {
            on_request::AtASend::Holds
        } else {
            on_request::AtASend::Closed
        }
    }
    fn close(&self) {
        Self::close(self);
    }
}

impl Requested for GeneratorView {
    fn open(self: &Rc<Self>) {
        Self::open(self);
    }
    fn close(&self) {
        Self::close(self);
    }
    fn when_ready(self: &Rc<Self>, then: Ready) {
        on_request::when_backed(self, |view| view.window.window(), then);
    }
}
