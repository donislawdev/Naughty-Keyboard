//! The generator window as the product wires it (`D178`, `D217`), with no
//! screen: what its keys do, driven through the toolkit as the system would
//! send them, what it hands the worker, where the keyboard goes, and what it
//! draws.
//!
//! # What this proves that `generator_form.rs` cannot
//!
//! The form decides what a digit means, and its own tests hand it presses
//! directly. Whether the WINDOW hands it the same presses is another question:
//! the keyboard has to stand in the first line, Tab has to reach every other
//! line and every choice, a line has to keep the keyboard while what it shows
//! changes, and the arrows, Enter and Esc have to be caught before a line sees
//! them.
//!
//! # What it cannot
//!
//! Move a real focus between the value window and this one - that is the
//! porcja okien, like every window's.

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod offscreen;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};

use nkb_adapters::generator_form::Opening;
use nkb_core::boundary::date::parse_day;
use nkb_core::boundary::{
    self, Content, DateNotation, DateRange, Decimal, FieldRule, Generator, Limit, NumberRange,
    Separator, Unit,
};
use nkb_gui::GeneratorWindow;
use nkb_gui::generator::{Asked, GeneratorView, Wiring};
use nkb_gui::live::Command;
use nkb_gui::packs::Keyboard;
use nkb_gui::value_window::ValueWindow;
use slint::platform::WindowEvent;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::{ComponentHandle, Model, SharedString};

const WIDTH: u32 = 520;
const HEIGHT: u32 = 640;

// The toolkit's codes for keys that type nothing, as `i-slint-common` 1.18.1
// `key_codes.rs` names them.
const BACKSPACE: &str = "\u{8}";
const TAB: &str = "\t";
const RETURN: &str = "\n";
const ESCAPE: &str = "\u{1b}";
const UP: &str = "\u{F700}";
const DOWN: &str = "\u{F701}";
const LEFT: &str = "\u{F702}";
const RIGHT: &str = "\u{F703}";

/// Copied rather than read, for the reason the palette test gives.
const ACCENT: (u8, u8, u8) = (0x7A, 0xA2, 0xF7);

fn tap(window: &GeneratorWindow, text: &str) {
    for event in [
        WindowEvent::KeyPressed {
            text: SharedString::from(text),
        },
        WindowEvent::KeyReleased {
            text: SharedString::from(text),
        },
    ] {
        window.window().dispatch_event(event);
    }
}

fn type_text(window: &GeneratorWindow, text: &str) {
    for character in text.chars() {
        tap(window, &character.to_string());
    }
}

/// What the keyboard and the value window were asked, in order.
type Record = Rc<RefCell<Vec<&'static str>>>;

struct Keys(Record);

impl Keyboard for Keys {
    fn remember(&self) {
        self.0.borrow_mut().push("remember");
    }
    fn take(&self, _window: Option<u64>) -> Result<(), String> {
        self.0.borrow_mut().push("take");
        Ok(())
    }
    fn give_back(&self, _window: Option<u64>) -> Result<(), String> {
        self.0.borrow_mut().push("give back");
        Ok(())
    }
}

struct Opened {
    view: Rc<GeneratorView>,
    record: Record,
    commands: Receiver<Command>,
    asked: Asked,
}

impl Opened {
    fn asked(&self) -> Vec<&'static str> {
        std::mem::take(&mut *self.record.borrow_mut())
    }

    fn window(&self) -> &GeneratorWindow {
        self.view.window()
    }

    /// Opens the window as a row of the value window does.
    fn open(&self, generator: Generator, rule: Option<FieldRule>) {
        self.asked.set(Some(Opening { generator, rule }));
        self.view.open();
        assert_eq!(self.asked.take(), None, "the opening was left behind");
    }
}

/// The window, wired as `main.rs` wires it, not opened yet.
fn wired() -> Opened {
    let record = Record::default();
    let (sent, commands) = mpsc::channel();
    let asked = Asked::default();
    let view = GeneratorView::new(
        GeneratorWindow::new().expect("the generator window must build"),
        Box::new(Keys(Rc::clone(&record))),
        Wiring {
            commands: sent,
            asked: Rc::clone(&asked),
            value_window: ValueWindow::new(
                Rc::default(),
                Box::new({
                    let record = Rc::clone(&record);
                    move || record.borrow_mut().push("hand over")
                }),
                Box::new({
                    let record = Rc::clone(&record);
                    move || record.borrow_mut().push("give way")
                }),
            ),
        },
        Box::new(|line| panic!("the window said {line:?} in the palette")),
    );
    Opened {
        view,
        record,
        commands,
        asked,
    }
}

/// What stands in every line, in order.
fn typed(window: &GeneratorWindow) -> Vec<String> {
    std::iter::once(window.get_first_line())
        .chain(window.get_other_lines().iter())
        .map(|line| line.text.to_string())
        .collect()
}

/// Which lines wear the edge of a wrong value.
fn at_fault(window: &GeneratorWindow) -> Vec<bool> {
    std::iter::once(window.get_first_line())
        .chain(window.get_other_lines().iter())
        .map(|line| line.at_fault)
        .collect()
}

/// The option in effect of every choice.
fn chosen(window: &GeneratorWindow) -> Vec<i32> {
    window.get_choices().iter().map(|one| one.chosen).collect()
}

fn titles(window: &GeneratorWindow) -> Vec<String> {
    window
        .get_rows()
        .iter()
        .map(|row| row.title.to_string())
        .collect()
}

fn pixel(buffer: &[offscreen::Pixel], x: u32, y: u32) -> (u8, u8, u8) {
    let p = buffer[(y * WIDTH + x) as usize];
    (p.r, p.g, p.b)
}

/// Rows of the picture between `from` and `to` on which at least `run` pixels
/// of the accent stand side by side: a ground, not an edge.
fn accent_ground_rows(buffer: &[offscreen::Pixel], from: u32, to: u32, run: u32) -> usize {
    (from..to)
        .filter(|&y| {
            let mut longest = 0;
            let mut now = 0;
            for x in 0..WIDTH {
                if pixel(buffer, x, y) == ACCENT {
                    now += 1;
                    longest = longest.max(now);
                } else {
                    now = 0;
                }
            }
            longest >= run
        })
        .count()
}

fn at_most(most: u32) -> FieldRule {
    FieldRule::Length(Limit::new(Unit::Graphemes, None, Some(most)).expect("a limit"))
}

/// Draws the window and saves the picture, which a person looks at.
fn picture(
    surface: &Rc<MinimalSoftwareWindow>,
    window: &GeneratorWindow,
    name: &str,
) -> (Vec<offscreen::Pixel>, String) {
    window.show().expect("shown");
    let picture = offscreen::draw(surface, WIDTH, HEIGHT);
    let path = offscreen::save(&picture, WIDTH, HEIGHT, name);
    (picture, path.display().to_string())
}

#[test]
fn a_limit_is_typed_with_the_keyboard_alone_and_its_values_go_to_the_palette() {
    let surface = offscreen::start(WIDTH, HEIGHT);
    let opened = wired();
    let window = opened.window();

    // The value window hands the keyboard over before this one shows, and
    // stays up until this one has taken it: hidden earlier, it left the
    // foreground to the application under test (`OBS-248`).
    opened.open(Generator::Length, None);
    assert_eq!(
        opened.asked(),
        ["hand over", "remember"],
        "the value window must hand over first and stay up while this one shows"
    );
    opened.view.take_with(None);
    assert_eq!(
        opened.asked(),
        ["take", "give way"],
        "the value window gives way once this one has taken the keyboard, not before"
    );
    opened.view.take_with(None);
    assert_eq!(
        opened.asked(),
        ["take"],
        "the value window gave way twice in one opening"
    );
    assert_eq!(window.get_heading(), "Length limit");
    assert_eq!(window.get_window_title(), "Naughty Keyboard - length limit");
    assert!(
        window.get_first_has_focus(),
        "the keyboard is not in the first line"
    );

    // Nothing typed: an invitation where the values will be, and no action.
    assert_eq!(window.get_rows().row_count(), 0);
    assert!(
        window.get_empty_text().starts_with("Type the limit"),
        "{}",
        window.get_empty_text()
    );
    assert!(!window.get_can_use());
    assert_eq!(at_fault(window), [false, false]);
    tap(window, RETURN);
    assert!(
        opened.commands.try_recv().is_err(),
        "Enter used the values of no limit"
    );
    assert!(
        opened.view.is_open(),
        "Enter closed a window that did nothing"
    );

    // Digits are the number, letters are not, Backspace takes the last away.
    type_text(window, "5x09");
    tap(window, BACKSPACE);
    assert_eq!(typed(window), ["50", ""]);
    assert!(window.get_can_use());
    assert_eq!(
        window.get_rows().row_count(),
        boundary::values(at_most(50)).len()
    );
    assert_eq!(window.get_selected(), 0);
    assert_eq!(titles(window)[0], "Empty value");
    let first = window.get_rows().row_data(1).expect("a second row");
    assert_eq!(
        (
            first.title.as_str(),
            first.detail.as_str(),
            first.badge.as_str()
        ),
        ("49 x a", "graphemes: 49", "inside the limit")
    );
    assert!(window.get_account().starts_with("values: "));

    // The arrows are caught before the line sees them: left and right step the
    // unit, the first choice, and stop at its ends.
    tap(window, LEFT);
    assert_eq!(chosen(window), [0, 0], "stepped before the first unit");
    for _ in 0..5 {
        tap(window, RIGHT);
    }
    assert_eq!(chosen(window), [3, 0], "the last unit, and no further");
    assert_eq!(typed(window), ["50", ""], "an arrow reached the line");

    // Tab is the toolkit's own: to the second line, to the unit, to what the
    // field takes, and back to the first line.
    tap(window, TAB);
    assert!(!window.get_first_has_focus());
    type_text(window, "18");
    assert_eq!(
        typed(window),
        ["50", "18"],
        "the second line did not keep the keyboard for both digits"
    );
    tap(window, TAB);
    tap(window, LEFT);
    assert_eq!(chosen(window), [2, 0], "the unit has the keyboard");
    type_text(window, "7");
    assert_eq!(typed(window), ["50", "18"], "a digit went past a choice");
    tap(window, TAB);
    tap(window, RIGHT);
    assert_eq!(
        chosen(window),
        [2, 1],
        "the second choice has the keyboard, and the arrow stepped another"
    );
    let (with_choice, path) = picture(&surface, window, "generator-choice.png");
    assert!(
        accent_ground_rows(&with_choice, 0, HEIGHT / 2, 24) >= 8,
        "the options in effect are not filled. Look at {path}"
    );
    tap(window, TAB);
    assert!(window.get_first_has_focus(), "Tab did not come back");
    tap(window, RIGHT);
    assert_eq!(
        chosen(window),
        [3, 1],
        "back on a line, the arrows step the first choice"
    );

    // Up and down move the start.
    let limit = Limit::new(Unit::Bytes, Some(18), Some(50))
        .and_then(|limit| limit.of_content(Content::Email))
        .expect("a limit");
    let rule = FieldRule::Length(limit);
    let values = boundary::values(rule);
    assert_eq!(window.get_rows().row_count(), values.len());
    tap(window, UP);
    assert_eq!(window.get_selected(), 0, "moved above the first value");
    tap(window, DOWN);
    tap(window, DOWN);
    assert_eq!(window.get_selected(), 2);

    // As it stands before Enter: the main action is the one ground of the
    // accent in the footer.
    let (before_enter, path) = picture(&surface, window, "generator-length.png");
    assert!(
        accent_ground_rows(&before_enter, HEIGHT - 60, HEIGHT, 60) >= 8,
        "the main action is not on a ground of the accent. Look at {path}"
    );

    tap(window, RETURN);
    assert_eq!(
        opened.commands.try_recv(),
        Ok(Command::UseMade {
            rule,
            start: Some(values[2].id()),
        })
    );
    assert_eq!(opened.asked(), ["give back"]);
    assert!(!opened.view.is_open());
    assert!(!window.window().is_visible());
}

/// A range of numbers and one of days are typed in the same window, opened
/// again after it was a limit's: other lines, other choices, and the keyboard
/// in the first line.
#[test]
fn a_range_of_numbers_and_one_of_days_are_typed_in_the_same_window() {
    let surface = offscreen::start(WIDTH, HEIGHT);
    let opened = wired();
    let window = opened.window();
    opened.open(Generator::Length, None);
    // Left with the keyboard on the second choice, which the next generator
    // does not have.
    for _ in 0..3 {
        tap(window, TAB);
    }
    tap(window, ESCAPE);

    opened.open(Generator::Number, None);
    assert_eq!(window.get_heading(), "Number range");
    assert!(
        window.get_first_has_focus(),
        "the keyboard is not in the first line"
    );
    type_text(window, "-1.5");
    tap(window, TAB);
    type_text(window, "10");
    tap(window, TAB);
    type_text(window, "0.5");
    tap(window, RIGHT);
    assert_eq!(
        typed(window),
        ["-1,5", "10", "0,5"],
        "the lines are written with the sign the field takes"
    );
    let number = |text: &str| Decimal::parse(text).ok();
    let rule = FieldRule::Number(
        NumberRange::new(
            number("-1.5"),
            number("10"),
            number("0.5"),
            Separator::Comma,
        )
        .expect("a range"),
    );
    let values = boundary::values(rule);
    assert_eq!(window.get_rows().row_count(), values.len());
    let badges: Vec<String> = window
        .get_rows()
        .iter()
        .map(|row| row.badge.to_string())
        .collect();
    for said in ["allowed", "not allowed", "depends on the field"] {
        assert!(badges.iter().any(|badge| badge == said), "{badges:?}");
    }
    let (_, path) = picture(&surface, window, "generator-number.png");
    tap(window, RETURN);
    assert_eq!(
        opened.commands.try_recv(),
        Ok(Command::UseMade { rule, start: None }),
        "look at {path}"
    );

    opened.open(Generator::Date, None);
    assert_eq!(window.get_heading(), "Date range");
    assert_eq!(typed(window), ["", ""], "the lines of another generator");
    assert!(window.get_first_has_focus());
    type_text(window, "20260101");
    tap(window, TAB);
    type_text(window, "2026-12-31");
    assert_eq!(typed(window), ["2026-01-01", "2026-12-31"]);
    for _ in 0..9 {
        tap(window, RIGHT);
    }
    let day = |text: &str| parse_day(text);
    let rule = FieldRule::Date(
        DateRange::new(
            day("2026-01-01"),
            day("2026-12-31"),
            DateNotation::ALL[DateNotation::ALL.len() - 1],
        )
        .expect("a range"),
    );
    assert_eq!(
        window.get_rows().row_count(),
        boundary::values(rule).len(),
        "the arrow stopped at the last way of writing a day"
    );
    let (_, path) = picture(&surface, window, "generator-date.png");
    tap(window, DOWN);
    tap(window, RETURN);
    assert_eq!(
        opened.commands.try_recv(),
        Ok(Command::UseMade {
            rule,
            start: Some(boundary::values(rule)[1].id()),
        }),
        "look at {path}"
    );
}

#[test]
fn the_line_at_fault_is_marked_and_the_list_says_why() {
    let surface = offscreen::start(WIDTH, HEIGHT);
    let opened = wired();
    let window = opened.window();
    opened.open(Generator::Length, None);
    type_text(window, "8");
    tap(window, TAB);
    type_text(window, "50");
    assert_eq!(at_fault(window), [false, true]);
    assert!(!window.get_can_use());
    assert_eq!(window.get_rows().row_count(), 0);
    assert_eq!(window.get_account(), "");
    assert_eq!(
        window.get_empty_text(),
        "The least is more than the most, so no length fits both."
    );
    let _ = picture(&surface, window, "generator-at-fault.png");

    // A click on a choice and on a row, as a mouse sends them.
    tap(window, BACKSPACE);
    assert!(window.get_can_use(), "5 to 8 is a limit");
    window.invoke_chosen(0, 2);
    assert_eq!(chosen(window), [2, 0]);
    window.invoke_chosen(5, 0);
    window.invoke_chosen(0, 9);
    window.invoke_chosen(-1, -1);
    assert_eq!(chosen(window), [2, 0], "a choice there is none of");
    window.invoke_clicked(3);
    assert_eq!(window.get_selected(), 3);
    window.invoke_clicked(999);
    assert_eq!(window.get_selected(), 3, "a row the list does not have");
    window.invoke_use();
    let rule = FieldRule::Length(Limit::new(Unit::Utf16, Some(5), Some(8)).expect("a limit"));
    assert_eq!(
        opened.commands.try_recv(),
        Ok(Command::UseMade {
            rule,
            start: Some(boundary::values(rule)[3].id()),
        })
    );

    // A day no calendar has is said in the line it stands in.
    opened.open(Generator::Date, None);
    tap(window, TAB);
    type_text(window, "20260231");
    assert_eq!(at_fault(window), [false, true]);
    assert!(!window.get_can_use());
}

#[test]
fn it_opens_on_the_rule_its_row_says_and_remembers_nothing() {
    let _surface = offscreen::start(WIDTH, HEIGHT);
    let opened = wired();
    let window = opened.window();

    opened.open(Generator::Length, Some(at_most(255)));
    assert_eq!(typed(window), ["255", ""]);
    assert_eq!(chosen(window), [0, 0]);
    assert!(window.get_can_use());

    // Esc closes, the keyboard goes back, nothing goes to the palette. Closed
    // before it took the keyboard, the window still has the value window give
    // way: it must not stay behind.
    opened.asked();
    tap(window, ESCAPE);
    assert_eq!(opened.asked(), ["give back", "give way"]);
    assert!(opened.commands.try_recv().is_err());

    // Nothing is remembered: the next opening is empty.
    opened.open(Generator::Length, None);
    assert_eq!(typed(window), ["", ""]);
    opened.view.close();

    // A limit in use is where the window opens, to change it from there.
    let limit = Limit::new(Unit::Utf16, Some(8), Some(50)).expect("a limit");
    opened.open(Generator::Length, Some(FieldRule::Length(limit)));
    assert_eq!(typed(window), ["50", "8"]);
    assert_eq!(chosen(window), [2, 0]);

    // Asked again while open, it keeps what is typed.
    type_text(window, "0");
    opened.asked();
    opened.open(Generator::Length, None);
    assert_eq!(typed(window), ["500", "8"]);
    assert_eq!(
        opened.asked(),
        Vec::<&str>::new(),
        "an open window asked again"
    );

    // The tester went to another window: closed, and the keyboard stays there.
    // The value window, still up as this opening never took the keyboard, goes.
    window.invoke_deactivated();
    assert!(!opened.view.is_open());
    assert_eq!(
        opened.asked(),
        ["give way"],
        "the keyboard was taken back, or the value window stayed"
    );
}
