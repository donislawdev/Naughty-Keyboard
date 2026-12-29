//! The list at the side of a page as data: groups that open and close, and what
//! is in them. One shape for packs, generators, tools and settings, so a hundred
//! packs or forty tools are a longer table and never a view of their own
//! (`D228`).
//!
//! No toolkit here: the windows draw these lines, and a terminal can draw the
//! same ones.

use std::collections::BTreeSet;

use crate::page::Changed;

/// A picture beside a line, by what it means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Icon {
    #[default]
    None,
    Person,
    Text,
    Number,
    File,
    Search,
    Shield,
    Globe,
    Recent,
    Folder,
    Ruler,
    Cursor,
    Appearance,
    Language,
    Keyboard,
    Assistant,
    Info,
    Code,
    Calendar,
    Check,
    /// The pages of the main window, as they stand at its left edge.
    Values,
    Generators,
    Tools,
}

/// What a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// A name over what follows, with nothing to choose.
    Heading,
    /// A group, open or closed.
    Group { open: bool },
    /// Something to choose, in a group or on its own.
    Thing { inside: bool },
}

/// One line, ready to draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub kind: LineKind,
    pub name: String,
    /// A second line under the name, or empty.
    pub below: String,
    /// Both again with marks around what a search found (`coded.rs`), or empty
    /// where nothing was found in them.
    pub name_marked: String,
    pub below_marked: String,
    /// A word or a number at the end of the line, or empty.
    pub trailing: String,
    pub icon: Icon,
    /// What the shortcuts work with now stands in this line, or inside this
    /// closed group.
    pub in_use: bool,
    /// The line below is a value, so it is drawn as one.
    pub sample: bool,
}

impl Line {
    /// A line with a name and nothing else to say.
    #[must_use]
    pub fn new(kind: LineKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
            below: String::new(),
            name_marked: String::new(),
            below_marked: String::new(),
            trailing: String::new(),
            icon: Icon::None,
            in_use: false,
            sample: false,
        }
    }
}

/// A group of the list: its name, and which things are in it, by their number in
/// the table of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelf {
    /// Empty for things that belong to no group: they are listed on their own,
    /// with no line over them and nothing to open.
    pub name: String,
    pub icon: Icon,
    pub things: Vec<usize>,
}

/// A place in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The group itself.
    Shelf(usize),
    /// A thing in a group. The same thing may stand in two groups.
    Thing { shelf: usize, thing: usize },
}

/// The groups, and which of them are open.
#[derive(Debug, Clone, Default)]
pub struct Shelves {
    shelves: Vec<Shelf>,
    /// Which group of the page's table each of them is, counted before the empty
    /// ones were left out. The name does not say it: it is another one in
    /// another language.
    ids: Vec<usize>,
    open: BTreeSet<usize>,
}

impl Shelves {
    /// The groups, each closed. A group with nothing in it is left out, so a
    /// page always hands over its whole table, in one order.
    #[must_use]
    pub fn new(shelves: Vec<Shelf>) -> Self {
        let (ids, shelves) = shelves
            .into_iter()
            .enumerate()
            .filter(|(_, shelf)| !shelf.things.is_empty())
            .unzip();
        Self {
            shelves,
            ids,
            open: BTreeSet::new(),
        }
    }

    /// Opens the groups that are open in `before` and closes the others: the
    /// same page over things read again, or in another language.
    pub fn open_as(&mut self, before: &Self) {
        let was: BTreeSet<usize> = before.open.iter().map(|&at| before.ids[at]).collect();
        self.open = (0..self.ids.len())
            .filter(|&at| was.contains(&self.ids[at]))
            .collect();
    }

    #[must_use]
    pub fn all(&self) -> &[Shelf] {
        &self.shelves
    }

    #[must_use]
    pub fn is_open(&self, shelf: usize) -> bool {
        self.open.contains(&shelf) || !self.is_named(shelf)
    }

    /// Whether a group has a line of its own.
    #[must_use]
    pub fn is_named(&self, shelf: usize) -> bool {
        self.shelves
            .get(shelf)
            .is_none_or(|shelf| !shelf.name.is_empty())
    }

    /// Opens or closes a group. The answer says whether anything changed.
    pub fn set_open(&mut self, shelf: usize, open: bool) -> bool {
        if shelf >= self.shelves.len() {
            return false;
        }
        if open {
            self.open.insert(shelf)
        } else {
            self.open.remove(&shelf)
        }
    }

    /// The lines of the list from the top: every group, and what is in the open
    /// ones.
    #[must_use]
    pub fn places(&self) -> Vec<Place> {
        let mut places = Vec::new();
        for (at, shelf) in self.shelves.iter().enumerate() {
            if self.is_named(at) {
                places.push(Place::Shelf(at));
            }
            if self.is_open(at) {
                places.extend(
                    shelf
                        .things
                        .iter()
                        .map(|&thing| Place::Thing { shelf: at, thing }),
                );
            }
        }
        places
    }

    /// Those lines as the rows of a page, which lists more than places.
    #[must_use]
    pub fn rows<R: From<Place>>(&self) -> Vec<R> {
        self.places().into_iter().map(R::from).collect()
    }

    /// Opens or closes a group of the list `rows`, with the arrows at `at`. They
    /// stay where they are, or come to the group when what they stood on is
    /// closed away in it.
    pub fn fold<R: Copy + PartialEq + From<Place>>(
        &mut self,
        rows: &mut Vec<R>,
        at: &mut Option<usize>,
        shelf: usize,
        open: bool,
    ) -> Changed {
        if !self.set_open(shelf, open) {
            return Changed::NOTHING;
        }
        let kept = at.map(|at| rows[at]);
        *rows = self.rows();
        *at = kept
            .and_then(|kept| rows.iter().position(|row| *row == kept))
            .or_else(|| row_of_shelf(rows, shelf));
        Changed {
            list: true,
            ..Changed::VALUE
        }
    }

    /// Where `thing` is shown to somebody who did not ask for a group: in an open
    /// one, or else in the last one that has it - the first is what was used
    /// lately.
    #[must_use]
    pub fn home_of(&self, thing: usize) -> Option<usize> {
        let holds = |at: &usize| self.holds(*at, thing);
        self.open
            .iter()
            .copied()
            .find(holds)
            .or_else(|| (0..self.shelves.len()).rev().find(holds))
    }

    #[must_use]
    pub fn holds(&self, shelf: usize, thing: usize) -> bool {
        self.shelves
            .get(shelf)
            .is_some_and(|shelf| shelf.things.contains(&thing))
    }
}

/// The line of a group in the list `rows`.
#[must_use]
pub fn row_of_shelf<R: PartialEq + From<Place>>(rows: &[R], shelf: usize) -> Option<usize> {
    let wanted = R::from(Place::Shelf(shelf));
    rows.iter().position(|row| *row == wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shelf(name: &str, things: &[usize]) -> Shelf {
        Shelf {
            name: name.to_owned(),
            icon: Icon::None,
            things: things.to_vec(),
        }
    }

    fn three() -> Shelves {
        Shelves::new(vec![
            shelf("lately", &[2, 0]),
            shelf("nothing", &[]),
            shelf("text", &[0, 1]),
            shelf("numbers", &[2, 3]),
        ])
    }

    #[test]
    fn a_group_with_nothing_in_it_is_not_listed() {
        let names: Vec<_> = three().all().iter().map(|s| s.name.clone()).collect();
        assert_eq!(names, ["lately", "text", "numbers"]);
    }

    #[test]
    fn an_open_group_shows_what_is_in_it_and_a_closed_one_its_name_alone() {
        let mut shelves = three();
        assert_eq!(
            shelves.places(),
            [Place::Shelf(0), Place::Shelf(1), Place::Shelf(2)]
        );
        assert!(shelves.set_open(1, true));
        assert!(!shelves.set_open(1, true), "it is open already");
        assert!(!shelves.set_open(9, true), "there is no such group");
        assert_eq!(
            shelves.places(),
            [
                Place::Shelf(0),
                Place::Shelf(1),
                Place::Thing { shelf: 1, thing: 0 },
                Place::Thing { shelf: 1, thing: 1 },
                Place::Shelf(2),
            ]
        );
    }

    #[test]
    fn things_of_no_group_are_listed_on_their_own() {
        let mut shelves = Shelves::new(vec![shelf("", &[0, 1]), shelf("numbers", &[2])]);
        let alone = [
            Place::Thing { shelf: 0, thing: 0 },
            Place::Thing { shelf: 0, thing: 1 },
            Place::Shelf(1),
        ];
        assert_eq!(shelves.places(), alone);
        shelves.set_open(0, false);
        assert_eq!(shelves.places(), alone, "there is nothing to close");
    }

    /// A group that came to have something in it moves the others along, and
    /// every name is another one in another language.
    #[test]
    fn the_groups_a_person_opened_stay_open_over_things_read_again() {
        let mut before = three();
        before.set_open(1, true);
        let mut after = Shelves::new(vec![
            shelf("ostatnio", &[2, 0]),
            shelf("cos nowego", &[4]),
            shelf("tekst", &[0, 1]),
            shelf("liczby", &[2, 3]),
        ]);
        after.set_open(0, true);
        after.open_as(&before);
        let open: Vec<bool> = (0..4).map(|at| after.is_open(at)).collect();
        assert_eq!(open, [false, false, true, false]);
        before.open_as(&after);
        assert!(before.is_open(1) && !before.is_open(0));
    }

    #[test]
    fn a_thing_in_two_groups_is_shown_where_it_can_be_seen() {
        let mut shelves = three();
        assert_eq!(shelves.home_of(0), Some(1), "both closed: its own group");
        shelves.set_open(0, true);
        assert_eq!(shelves.home_of(0), Some(0), "already in sight");
        assert_eq!(shelves.home_of(1), Some(1));
        assert_eq!(shelves.home_of(7), None);
    }
}
