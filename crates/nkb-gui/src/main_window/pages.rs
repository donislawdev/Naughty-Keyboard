//! What the main window needs of a page, and the list beside it that every page
//! draws.
//!
//! The window knows no page by what is in it: it hands a key to the one that is
//! shown and does what the page answers. So a new page is a new [`Shown`], and
//! nothing about the keyboard, the search or the way out of the window is
//! written twice.

use std::rc::Rc;

use nkb_adapters::page::{self, Changed, Step};
use nkb_adapters::query::KeyPress;
use nkb_adapters::side_list::{Icon, Line, LineKind};
use slint::{ModelRc, VecModel};

use crate::live::{Command, InUseNow};
use crate::look::{Head, IconName, MainWindow, SideLine, Sight};
use crate::rows::put;

/// What Enter came to on a page.
#[derive(Debug)]
pub enum Came {
    /// Something on the page changed, or nothing did.
    Stayed(Changed),
    /// What is shown is to be used: the worker is asked, and the window goes.
    Use(Command),
}

/// One page of the window, as the window sees it.
pub trait Shown {
    /// Draws what changed.
    fn draw(&self, window: &MainWindow, side: &Side, changed: Changed);

    /// Scrolls the lists to where the arrows stand.
    fn look_there(&self, window: &MainWindow);

    /// Whether the arrow keys move in the list, and not on the page beside it.
    fn in_list(&self, window: &MainWindow) -> bool;

    /// The arrow keys are for the list again.
    fn to_list(&self) -> Changed;

    /// Puts the keyboard where a person starts on this page, when that is not the
    /// list. The window has just taken it for the list.
    fn start(&self, _: &MainWindow) {}
    /// A person is back in the window, and may have changed something elsewhere
    /// that the page shows.
    fn seen_again(&self, _: &MainWindow) {}

    /// Whether the page has lines of its own to type in. A letter pressed
    /// there and not wanted there is not one for the search.
    fn has_lines(&self) -> bool;

    /// A key press for the search. The answer says whether it was one.
    fn press(&self, press: KeyPress<'_>) -> (bool, Changed);

    /// Clears the search. The answer says whether there was one.
    fn wipe(&self) -> bool;

    /// One move of the arrow keys.
    fn step(&self, window: &MainWindow, step: Step) -> Changed;

    fn enter(&self, window: &MainWindow) -> Came;

    /// A click on a line of the list.
    fn pick(&self, window: &MainWindow, row: usize) -> Changed;

    /// The shortcuts work with something else now.
    fn told(&self, now: &InUseNow) -> Changed;
}

/// The lines of the list, kept between changes so that only what is new is made.
/// One for the window: the pages take turns in it.
pub struct Side {
    lines: Rc<VecModel<SideLine>>,
}

/// What the list says now.
pub struct Listed<'a> {
    pub lines: &'a [Line],
    pub query: &'a str,
    /// How much a search found, or empty without one.
    pub found: String,
    /// Why there is nothing to list, when that is not the search.
    pub nothing: &'a str,
}

impl Side {
    /// Gives the window its list, with no line in it yet.
    #[must_use]
    pub fn on(window: &MainWindow) -> Self {
        let lines = Rc::default();
        window.set_lines(ModelRc::from(Rc::clone(&lines)));
        Self { lines }
    }

    pub(super) fn draw(&self, window: &MainWindow, listed: Listed<'_>) {
        put(&self.lines, side_lines(listed.lines));
        window.set_query(listed.query.into());
        window.set_found(listed.found.into());
        window.set_nothing(listed.nothing.into());
    }
}

/// The lines as the view takes them. Public for the gallery of the parts, which
/// shows them alone.
#[must_use]
pub fn side_lines(lines: &[Line]) -> Vec<SideLine> {
    lines.iter().enumerate().map(side_line).collect()
}

/// Which line is shown on the page, and the group the arrows stand on.
pub(super) fn mark(window: &MainWindow, chosen: Option<usize>, group: Option<usize>) {
    window.set_chosen(row(chosen));
    window.set_group(row(group));
}

/// Asks the lists to bring these rows into sight.
pub(super) fn look_at(window: &MainWindow, line: Option<usize>, value: Option<usize>) {
    let turn = window.get_sight().turn;
    window.set_sight(Sight {
        line: row(line),
        value: row(value),
        turn: turn.wrapping_add(1),
    });
}

/// A row as the view counts them, and none as it writes none.
pub(super) fn row(at: Option<usize>) -> i32 {
    at.and_then(|at| i32::try_from(at).ok()).unwrap_or(-1)
}

fn side_line((at, line): (usize, &Line)) -> SideLine {
    let (group, folds, open, inside) = match line.kind {
        LineKind::Heading => (true, false, false, false),
        LineKind::Group { open } => (true, true, open, false),
        LineKind::Thing { inside } => (false, false, false, inside),
    };
    SideLine {
        id: row(Some(at)),
        group,
        folds,
        open,
        inside,
        name: line.name.as_str().into(),
        below: line.below.as_str().into(),
        name_marked: line.name_marked.as_str().into(),
        below_marked: line.below_marked.as_str().into(),
        count: line.trailing.as_str().into(),
        icon: icon(line.icon),
        in_use: line.in_use,
        sample: line.sample,
    }
}

const fn icon(icon: Icon) -> IconName {
    match icon {
        Icon::None => IconName::None,
        Icon::Person => IconName::Person,
        Icon::Text => IconName::Text,
        Icon::Number => IconName::Number,
        Icon::File => IconName::File,
        Icon::Search => IconName::Search,
        Icon::Shield => IconName::Shield,
        Icon::Globe => IconName::Globe,
        Icon::Recent => IconName::Recent,
        Icon::Folder => IconName::Folder,
        Icon::Ruler => IconName::Ruler,
        Icon::Cursor => IconName::Cursor,
        Icon::Appearance => IconName::Appearance,
        Icon::Language => IconName::Language,
        Icon::Keyboard => IconName::Keyboard,
        Icon::Assistant => IconName::Assistant,
        Icon::Info => IconName::Info,
        Icon::Code => IconName::Code,
        Icon::Calendar => IconName::Calendar,
        Icon::Check => IconName::Check,
        Icon::Values => IconName::Values,
        Icon::Generators => IconName::Generators,
        Icon::Tools => IconName::Tools,
    }
}

pub(super) fn head(head: page::Head) -> Head {
    Head {
        name: head.name.into(),
        about: head.about.into(),
        count: head.count.into(),
        mark: head.mark.into(),
    }
}
