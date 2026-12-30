//! A list of things to choose from beside a page - generators, tools, settings, the
//! topics of the help - in groups and with a search over it, with no window.
//!
//! The packs have a list of their own (`values_page`), because a search there
//! finds what is inside a pack too. Everything else the main window lists is a
//! name, a sentence and a group, and that is this list: a new tool is one more
//! [`Thing`] in a table, however many there are already.

use crate::coded::found;
use crate::i18n;
use crate::page::{Changed, Step};
use crate::picker::haystack::{Haystack, words_of};
use crate::query::{KeyPress, Pressed, Query};
use crate::side_list::{Icon, Line, LineKind, Place, Shelf, Shelves, row_of_shelf};

/// Up to this many things the groups all stand open: they fit on one screen, and
/// a closed group would hide what there is room to show.
const FITS: usize = 12;

/// One thing to choose.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Thing {
    pub name: String,
    /// What it is for, in one short sentence.
    pub about: String,
    /// Its own picture, where it stands in no group that has one.
    pub icon: Icon,
    /// What its page says, where the search is to find it by that too. The list
    /// shows none of it.
    pub inside: String,
}

/// Things that belong together, under one name - or under none, for a short list
/// that needs no groups. What each is for is then said on its page, and in the
/// list only while a search may have found it by that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    pub icon: Icon,
    pub things: Vec<Thing>,
}

/// A line of the list, by what it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Place(Place),
    Found(usize),
}

impl From<Place> for Row {
    fn from(place: Place) -> Self {
        Self::Place(place)
    }
}

/// The list. A thing is known by its number, counted through the groups in the
/// order they stand.
#[derive(Debug, Clone)]
pub struct ThingList {
    things: Vec<Thing>,
    shelves: Shelves,
    query: Query,
    rows: Vec<Row>,
    /// Where the arrows stand.
    at: Option<usize>,
    chosen: usize,
}

impl ThingList {
    /// The list with `chosen` shown on the page.
    #[must_use]
    pub fn new(groups: Vec<Group>, chosen: usize) -> Self {
        let (things, shelves) = shelved(groups);
        let mut list = Self {
            chosen: chosen.min(things.len().saturating_sub(1)),
            things,
            shelves,
            query: Query::default(),
            rows: Vec::new(),
            at: None,
        };
        if list.things.len() <= FITS {
            for shelf in 0..list.shelves.all().len() {
                list.shelves.set_open(shelf, true);
            }
        }
        list.list_again();
        list
    }

    /// The same list in other words: the windows speak another language now.
    pub fn reword(&mut self, groups: Vec<Group>) {
        let (things, shelves) = shelved(groups);
        self.things = things;
        let before = std::mem::replace(&mut self.shelves, shelves);
        self.shelves.open_as(&before);
        self.query_changed();
    }

    /// The lines without a search, the arrows on the thing that is shown.
    fn list_again(&mut self) {
        if let Some(shelf) = self.shelves.home_of(self.chosen) {
            self.shelves.set_open(shelf, true);
        }
        self.rows = self.shelves.rows();
        self.at = self.row_of_chosen();
    }

    fn query_changed(&mut self) {
        let words = words_of(self.query.as_str());
        if words.is_empty() {
            self.list_again();
            return;
        }
        self.rows = self
            .things
            .iter()
            .enumerate()
            .filter(|(_, thing)| {
                Haystack::new(&[&thing.name, &thing.about, &thing.inside], []).matches(&words)
            })
            .map(|(at, _)| Row::Found(at))
            .collect();
        self.at = None;
        if !self.rows.is_empty() {
            self.go_to(0);
        }
    }

    fn row_of_chosen(&self) -> Option<usize> {
        self.rows.iter().position(|row| match *row {
            Row::Place(Place::Thing { thing, .. }) | Row::Found(thing) => thing == self.chosen,
            Row::Place(Place::Shelf(_)) => false,
        })
    }

    /// A key press for the search. The answer says whether it was one, and what
    /// changed.
    pub fn press(&mut self, press: KeyPress<'_>) -> (bool, Changed) {
        let pressed = self.query.press(press);
        if pressed == Pressed::Changed {
            self.query_changed();
        }
        pressed.of_a_page()
    }

    /// Clears the search. The answer says whether there was one.
    pub fn wipe(&mut self) -> bool {
        let wiped = self.query.wipe();
        if wiped {
            self.query_changed();
        }
        wiped
    }

    /// A click on a line: a group opens or closes, a thing is shown.
    pub fn pick(&mut self, row: usize) -> Changed {
        match self.rows.get(row) {
            None => Changed::NOTHING,
            Some(&Row::Place(Place::Shelf(shelf))) => {
                self.fold(shelf, !self.shelves.is_open(shelf))
            }
            Some(_) => self.go_to(row),
        }
    }

    /// Enter in the list, or the right arrow: `None` when it means the thing
    /// that is shown, and else what it changed - a group opened, or nothing where
    /// a search found nothing.
    pub fn enter(&mut self) -> Option<Changed> {
        match self.at.map(|at| self.rows[at]) {
            None => Some(Changed::NOTHING),
            Some(Row::Place(Place::Shelf(shelf))) => {
                Some(self.fold(shelf, !self.shelves.is_open(shelf)))
            }
            Some(_) => None,
        }
    }

    /// Shows a thing nobody pointed at in the list: the tool after this one, or
    /// the one a link leads to. A search that does not find it goes, or the page
    /// would show something its own list denies.
    pub fn show(&mut self, thing: usize) -> Changed {
        if thing >= self.things.len() || thing == self.chosen {
            return Changed::NOTHING;
        }
        self.chosen = thing;
        match self.row_of_chosen() {
            Some(row) => self.at = Some(row),
            None => {
                self.query.wipe();
                self.list_again();
            }
        }
        Changed::ALL
    }

    /// Moves in the list, and shows what it came to. Right opens a group and left
    /// goes out of it.
    pub fn step(&mut self, step: Step) -> Changed {
        let here = self.at.map(|at| self.rows[at]);
        match (step, here) {
            (Step::In, Some(Row::Place(Place::Shelf(shelf)))) if !self.shelves.is_open(shelf) => {
                self.fold(shelf, true)
            }
            (Step::In, Some(Row::Place(Place::Shelf(_)))) => self.step(Step::Down),
            (Step::Out, Some(Row::Place(Place::Shelf(shelf)))) => self.fold(shelf, false),
            (Step::Out, Some(Row::Place(Place::Thing { shelf, .. }))) => {
                row_of_shelf(&self.rows, shelf).map_or(Changed::NOTHING, |row| self.go_to(row))
            }
            (Step::In | Step::Out, _) => Changed::NOTHING,
            _ => {
                let Some(last) = self.rows.len().checked_sub(1) else {
                    return Changed::NOTHING;
                };
                let to = self.at.map_or(0, |at| step.from(at, last));
                if self.at == Some(to) {
                    Changed::NOTHING
                } else {
                    self.go_to(to)
                }
            }
        }
    }

    fn go_to(&mut self, row: usize) -> Changed {
        self.at = Some(row);
        let chosen = match self.rows[row] {
            Row::Place(Place::Thing { thing, .. }) | Row::Found(thing) => thing,
            Row::Place(Place::Shelf(_)) => self.chosen,
        };
        let page = chosen != self.chosen;
        self.chosen = chosen;
        Changed {
            page,
            ..Changed::VALUE
        }
    }

    fn fold(&mut self, shelf: usize, open: bool) -> Changed {
        self.shelves.fold(&mut self.rows, &mut self.at, shelf, open)
    }

    /// The thing on the page, by its number.
    #[must_use]
    pub const fn chosen(&self) -> usize {
        self.chosen
    }

    #[must_use]
    pub fn query(&self) -> &str {
        self.query.as_str()
    }

    /// How much a search found, or empty without one.
    #[must_use]
    pub fn found(&self) -> String {
        if words_of(self.query.as_str()).is_empty() {
            return String::new();
        }
        i18n::found_count(self.rows.len())
    }

    /// The line of the thing on the page, when it is in the list and the arrows
    /// are not on a group.
    #[must_use]
    pub fn chosen_row(&self) -> Option<usize> {
        self.row_of_chosen()
    }

    /// The group the arrows stand on, when they stand on one.
    #[must_use]
    pub fn cursor_row(&self) -> Option<usize> {
        self.at
            .filter(|&at| matches!(self.rows[at], Row::Place(Place::Shelf(_))))
    }

    /// Where the arrows stand, for the window to bring into sight.
    #[must_use]
    pub const fn at(&self) -> Option<usize> {
        self.at
    }

    /// The lines from the top. `in_use` is the thing the shortcuts work with.
    #[must_use]
    pub fn lines(&self, in_use: Option<usize>) -> Vec<Line> {
        let words = words_of(self.query.as_str());
        self.rows
            .iter()
            .map(|row| match *row {
                Row::Place(Place::Shelf(at)) => self.shelf_line(at, in_use),
                Row::Place(Place::Thing { shelf, thing }) => {
                    let inside = self.shelves.is_named(shelf);
                    let line = self.thing_line(thing, inside, in_use);
                    Line {
                        below: if inside { line.below } else { String::new() },
                        ..line
                    }
                }
                Row::Found(thing) => {
                    let line = self.thing_line(thing, false, in_use);
                    Line {
                        name_marked: found(&line.name, &words),
                        below_marked: found(&line.below, &words),
                        ..line
                    }
                }
            })
            .collect()
    }

    fn shelf_line(&self, at: usize, in_use: Option<usize>) -> Line {
        let shelf = &self.shelves.all()[at];
        let open = self.shelves.is_open(at);
        Line {
            trailing: shelf.things.len().to_string(),
            icon: shelf.icon,
            // Closed, the group says it for what is in it.
            in_use: !open && in_use.is_some_and(|thing| self.shelves.holds(at, thing)),
            ..Line::new(LineKind::Group { open }, &shelf.name)
        }
    }

    fn thing_line(&self, at: usize, inside: bool, in_use: Option<usize>) -> Line {
        let thing = &self.things[at];
        Line {
            below: thing.about.clone(),
            icon: thing.icon,
            in_use: in_use == Some(at),
            ..Line::new(LineKind::Thing { inside }, &thing.name)
        }
    }
}

/// The things in a row, and the groups that hold them by number.
fn shelved(groups: Vec<Group>) -> (Vec<Thing>, Shelves) {
    let mut things = Vec::new();
    let shelves = groups
        .into_iter()
        .map(|group| {
            let from = things.len();
            things.extend(group.things);
            Shelf {
                name: group.name,
                icon: group.icon,
                things: (from..things.len()).collect(),
            }
        })
        .collect();
    (things, Shelves::new(shelves))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::query::BACKSPACE;

    fn table(sizes: &[usize]) -> Vec<Group> {
        let mut number = 0;
        sizes
            .iter()
            .enumerate()
            .map(|(group, &size)| Group {
                name: format!("Group {group}"),
                icon: Icon::Text,
                things: (0..size)
                    .map(|_| {
                        number += 1;
                        Thing {
                            name: format!("Thing {number}"),
                            about: format!(
                                "Made for {}",
                                if number % 2 == 0 { "even" } else { "odd" }
                            ),
                            ..Thing::default()
                        }
                    })
                    .collect(),
            })
            .collect()
    }

    fn names(list: &ThingList) -> Vec<String> {
        list.lines(None).into_iter().map(|line| line.name).collect()
    }

    fn typed(list: &mut ThingList, text: &str) {
        for letter in text.chars() {
            list.press(KeyPress {
                text: letter.encode_utf8(&mut [0; 4]),
                control: false,
                alt: false,
                meta: false,
            });
        }
    }

    #[test]
    fn a_short_list_stands_open_and_a_long_one_shows_its_groups() {
        assert_eq!(names(&ThingList::new(table(&[2, 1]), 0)).len(), 5);
        let long = ThingList::new(table(&[10, 10, 10]), 12);
        assert_eq!(
            names(&long).len(),
            13,
            "only the group of what is shown is open"
        );
        assert_eq!(long.chosen_row(), Some(4));
    }

    #[test]
    fn a_thing_shown_from_elsewhere_is_in_the_list_even_past_a_search() {
        let mut list = ThingList::new(table(&[10, 10]), 0);
        assert_eq!(list.show(14), Changed::ALL);
        assert_eq!(list.chosen(), 14);
        assert!(list.chosen_row().is_some(), "its group stands open");
        assert_eq!(list.at(), list.chosen_row());

        typed(&mut list, "even");
        assert_eq!(list.show(3), Changed::ALL, "number 4 is even");
        assert_eq!(list.query(), "even", "so the search may stay");
        list.show(2);
        assert_eq!((list.query(), list.chosen()), ("", 2));
        assert!(list.chosen_row().is_some());

        assert_eq!(list.show(2), Changed::NOTHING);
        assert_eq!(list.show(20), Changed::NOTHING, "there is no such thing");
    }

    #[test]
    fn a_search_finds_by_name_and_by_what_it_is_for_and_shows_the_first() {
        let mut list = ThingList::new(table(&[2, 2]), 0);
        typed(&mut list, "even");
        assert_eq!(names(&list), ["Thing 2", "Thing 4"]);
        assert_eq!(list.chosen(), 1);
        assert!(!list.lines(None)[0].below_marked.is_empty());
        assert!(!list.found().is_empty());

        typed(&mut list, "xyz");
        assert!(names(&list).is_empty());
        assert_eq!(list.chosen(), 1, "the page stays as it was");
        assert_eq!(list.enter(), Some(Changed::NOTHING));

        assert!(list.wipe());
        assert!(!list.wipe());
        assert_eq!(names(&list).len(), 6);
        assert_eq!(list.at(), list.chosen_row());
    }

    #[test]
    fn enter_opens_a_group_and_goes_to_a_thing() {
        let mut list = ThingList::new(table(&[2]), 1);
        assert_eq!(list.enter(), None);
        list.step(Step::Out);
        assert_eq!(list.cursor_row(), Some(0));
        assert!(list.enter().is_some_and(|changed| changed.list));
        assert_eq!(names(&list), ["Group 0"]);
        assert_eq!(list.chosen(), 1, "closing a group chooses nothing");
        list.step(Step::In);
        list.step(Step::In);
        assert_eq!(list.chosen(), 0);
    }

    #[test]
    fn what_is_in_use_is_said_by_its_line_or_by_its_closed_group() {
        let mut list = ThingList::new(table(&[2, 1]), 0);
        let marked = |list: &ThingList| -> Vec<String> {
            let lines = list.lines(Some(1)).into_iter();
            lines
                .filter(|line| line.in_use)
                .map(|line| line.name)
                .collect()
        };
        assert_eq!(marked(&list), ["Thing 2"]);
        list.pick(0);
        assert_eq!(marked(&list), ["Group 0"]);
    }

    /// Settings are few and need no group: each has its own picture, and what it
    /// is about comes into the list only with a search, which may have found it
    /// by that.
    #[test]
    fn things_under_no_name_stand_alone_and_say_what_they_are_for_once_searched() {
        let alone = |name: &str, icon| Thing {
            name: name.to_owned(),
            about: format!("{name} and more"),
            icon,
            inside: String::from("said on the page"),
        };
        let mut list = ThingList::new(
            vec![Group {
                name: String::new(),
                icon: Icon::None,
                things: vec![alone("Looks", Icon::Appearance), alone("Keys", Icon::Info)],
            }],
            1,
        );
        assert_eq!(names(&list), ["Looks", "Keys"]);
        let lines = list.lines(None);
        assert_eq!(lines[0].icon, Icon::Appearance);
        assert!(lines.iter().all(|line| line.below.is_empty()));
        assert!(
            lines
                .iter()
                .all(|line| line.kind == LineKind::Thing { inside: false })
        );
        assert_eq!(list.chosen_row(), Some(1));
        assert_eq!(list.enter(), None);
        assert_eq!(list.step(Step::Out), Changed::NOTHING, "out of nothing");

        typed(&mut list, "more");
        assert_eq!(list.lines(None)[1].below, "Keys and more");

        list.wipe();
        typed(&mut list, "on the page");
        assert_eq!(names(&list), ["Looks", "Keys"], "found by what a page says");
    }

    /// What a person can do with the list, for the property below.
    #[derive(Debug, Clone)]
    enum Did {
        Typed(char),
        Rubbed,
        Wiped,
        Picked(usize),
        Entered,
        Stepped(Step),
        Reworded,
    }

    fn did() -> impl Strategy<Value = Did> {
        prop_oneof![
            prop::sample::select(vec!['t', '1', ' ', 'z', 'o']).prop_map(Did::Typed),
            Just(Did::Rubbed),
            Just(Did::Wiped),
            (0usize..40).prop_map(Did::Picked),
            Just(Did::Entered),
            prop::sample::select(vec![
                Step::Up,
                Step::Down,
                Step::PageUp,
                Step::PageDown,
                Step::First,
                Step::Last,
                Step::In,
                Step::Out,
            ])
            .prop_map(Did::Stepped),
            Just(Did::Reworded),
        ]
    }

    proptest! {
        /// Whatever is typed, clicked and folded, the list points only at lines
        /// it has, and something is always chosen while there is anything.
        #[test]
        fn the_list_never_points_outside_itself(
            sizes in prop::collection::vec(0usize..9, 0..5),
            chosen in 0usize..50,
            what in prop::collection::vec(did(), 0..40),
        ) {
            let mut list = ThingList::new(table(&sizes), chosen);
            let all: usize = sizes.iter().sum();
            for one in what {
                match one {
                    Did::Typed(letter) => typed(&mut list, &letter.to_string()),
                    Did::Rubbed => typed(&mut list, BACKSPACE),
                    Did::Wiped => { list.wipe(); }
                    Did::Picked(row) => { list.pick(row); }
                    Did::Entered => { list.enter(); }
                    Did::Stepped(step) => { list.step(step); }
                    Did::Reworded => list.reword(table(&sizes)),
                }
                let lines = list.lines(Some(0)).len();
                prop_assert!(all == 0 || list.chosen() < all);
                for row in [list.at(), list.chosen_row(), list.cursor_row()].into_iter().flatten() {
                    prop_assert!(row < lines);
                }
            }
        }
    }
}
