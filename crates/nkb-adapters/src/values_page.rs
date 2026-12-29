//! The page of the packs and their values: what is listed, what is chosen and
//! what a key does, with no window (`D228`).
//!
//! # Two places the arrow keys can be
//!
//! The list of packs on the left, and the values of the chosen pack beside it.
//! Up and down move in one of them, right goes from a pack to its values and
//! left comes back. Letters always search, wherever the arrows are, so there is
//! no field to click first (`D85`: the page has no field, it keeps the query).
//!
//! # What is chosen, and what is shown
//!
//! The page on the right always shows a pack and one of its values, also while
//! the arrows stand on the name of a group. A search shows its first answer at
//! once, so what Enter will do is on the screen before it is pressed.
//!
//! # Where the parts stand
//!
//! `library.rs` keeps the packs, `groups.rs` says which group each is in,
//! `searching.rs` finds, `detail.rs` words a value, `moves.rs` is what the
//! arrows do, and `drawn.rs` says what to draw. This file holds the state. The
//! windows draw it, and the terminal interface planned next can draw the same.

use std::borrow::Cow;

use nkb_app::advance_sequence::ShownValue;
use nkb_core::identity::ValueKey;
use nkb_core::value::ValueBody;

use crate::page::{Changed, Step};
use crate::query::{KeyPress, Pressed, Query};
use crate::side_list::{Place, Shelves};

mod detail;
mod drawn;
mod groups;
mod library;
mod moves;
mod searching;
#[cfg(test)]
mod tests;

pub use detail::{Detail, Sign, ValueLine};
pub use library::Library;
use searching::Index;

/// How many packs "Recently used" lists. More would push the groups off the first
/// screen, and the list is there to skip them.
const LATELY: usize = 5;

/// What the shortcuts work with, as the page is told it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Now {
    /// The pack in use, and the value the next press types - none at the end of
    /// a pack, or while the shortcuts type values made for a limit.
    pub pack: Option<String>,
    pub next: Option<String>,
    /// The values chosen last, the latest first.
    pub recent: Vec<ValueKey>,
    /// The shortcut that types the next value, as this system writes it.
    pub keys: Option<String>,
    /// The shortcuts type values made for a limit, which are of no pack.
    pub made: bool,
}

/// What Enter comes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entered {
    /// The value shown becomes the one the shortcut types next.
    Use(ValueKey),
    /// A group opened or closed, or there was nothing to do.
    Stayed(Changed),
}

/// A line of the list, by what it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Place(Place),
    /// Over the packs a search found, and over the values of one pack.
    PacksHeading,
    ValuesHeading(usize),
    FoundPack(usize),
    FoundValue {
        pack: usize,
        value: usize,
    },
}

/// The pack on the right and the value of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shown {
    pack: usize,
    value: usize,
}

/// The page.
#[derive(Debug, Clone)]
pub struct ValuesPage {
    library: Library,
    now: Now,
    shelves: Shelves,
    query: Query,
    /// Made at the first letter of a search.
    index: Option<Index>,
    rows: Vec<Row>,
    /// Where the arrows stand in the list.
    at: Option<usize>,
    shown: Option<Shown>,
    in_values: bool,
}

impl ValuesPage {
    /// The page opens on the pack in use and its next value, or on the first
    /// pack that loads.
    #[must_use]
    pub fn new(library: Library, now: Now) -> Self {
        let lately = lately(&library, &now);
        let used = !lately.is_empty();
        let shelves = Shelves::new(groups::shelves(&library.packs, lately));
        let mut page = Self {
            library,
            now,
            shelves,
            query: Query::default(),
            index: None,
            rows: Vec::new(),
            at: None,
            shown: None,
            in_values: false,
        };
        page.shown = page.next_place().or_else(|| page.first_place());
        // What was used lately is what most visits come for.
        if used {
            page.shelves.set_open(0, true);
        }
        page.list_again();
        page
    }

    /// The same page with `query` typed already - what was typed while the packs
    /// were being read.
    #[must_use]
    pub fn with_query(mut self, query: &str) -> Self {
        if !query.is_empty() {
            self.query = Query::typed(query);
            self.search_again();
        }
        self
    }

    /// The value the shortcut types next, where the pack in use is listed. At the
    /// end of a pack, its first one: that is where the page opens.
    fn next_place(&self) -> Option<Shown> {
        let pack = self.library.position(self.now.pack.as_deref()?)?;
        let next = self.now.next.as_deref();
        let value = next.and_then(|id| self.value_position(pack, id));
        Some(Shown {
            pack,
            value: value.unwrap_or(0),
        })
    }

    fn first_place(&self) -> Option<Shown> {
        let shelved = self.shelves.all().iter().flat_map(|shelf| &shelf.things);
        let loads = |at: &&usize| self.library.packs[**at].pack.is_some();
        shelved
            .clone()
            .find(loads)
            .or_else(|| shelved.clone().next())
            .map(|&pack| Shown { pack, value: 0 })
    }

    fn value_position(&self, pack: usize, id: &str) -> Option<usize> {
        self.library.packs[pack]
            .values()
            .iter()
            .position(|value| value.id == id)
    }

    /// The lines without a search, the arrows on the pack that is shown.
    fn list_again(&mut self) {
        if let Some(shown) = self.shown
            && let Some(shelf) = self.shelves.home_of(shown.pack)
        {
            self.shelves.set_open(shelf, true);
        }
        self.rows = self.shelves.places().into_iter().map(Row::Place).collect();
        self.at = None;
        self.at = self.shown_row();
    }

    /// The lines of a search, the arrows on its first answer.
    fn search_again(&mut self) {
        let index = self.index.get_or_insert_with(|| Index::of(&self.library));
        self.rows = index.rows(self.query.as_str());
        self.at = None;
        self.in_values = false;
        self.step(Step::First);
    }

    fn is_searching(&self) -> bool {
        // A query of spaces alone has no word to look for.
        !self.query.as_str().trim().is_empty()
    }

    /// A key press for the search. The answer says whether it was one, and what
    /// changed.
    pub fn press(&mut self, press: KeyPress<'_>) -> (bool, Changed) {
        match self.query.press(press) {
            Pressed::NotOurs => (false, Changed::NOTHING),
            Pressed::Unchanged => (true, Changed::NOTHING),
            Pressed::Changed => {
                self.query_changed();
                (true, Changed::ALL)
            }
        }
    }

    /// Clears the search. The answer says whether there was one.
    pub fn wipe(&mut self) -> bool {
        if self.query.as_str().is_empty() {
            return false;
        }
        self.query = Query::default();
        self.query_changed();
        true
    }

    fn query_changed(&mut self) {
        if self.is_searching() {
            self.search_again();
        } else {
            self.in_values = false;
            self.list_again();
        }
    }

    /// A click on a line of the list: a group opens or closes, anything else is
    /// shown.
    pub fn pick(&mut self, row: usize) -> Changed {
        match self.rows.get(row) {
            None | Some(Row::PacksHeading | Row::ValuesHeading(_)) => Changed::NOTHING,
            Some(&Row::Place(Place::Shelf(shelf))) => {
                self.fold(shelf, !self.shelves.is_open(shelf))
            }
            Some(_) => {
                self.in_values = false;
                self.go_to(row)
            }
        }
    }

    /// Opens or closes a group. The arrows stay where they are, or come to the
    /// group when what they stood on is closed away in it.
    fn fold(&mut self, shelf: usize, open: bool) -> Changed {
        if !self.shelves.set_open(shelf, open) {
            return Changed::NOTHING;
        }
        let kept = self.at.map(|at| self.rows[at]);
        self.rows = self.shelves.places().into_iter().map(Row::Place).collect();
        self.at = kept
            .and_then(|kept| self.rows.iter().position(|row| *row == kept))
            .or_else(|| self.shelf_row(shelf));
        Changed {
            list: true,
            page: false,
            value: true,
        }
    }

    fn shelf_row(&self, shelf: usize) -> Option<usize> {
        let wanted = Row::Place(Place::Shelf(shelf));
        self.rows.iter().position(|row| *row == wanted)
    }

    /// A click on a value of the pack that is shown.
    pub fn pick_value(&mut self, value: usize) -> Changed {
        let Some(shown) = self.shown else {
            return Changed::NOTHING;
        };
        if value >= self.library.packs[shown.pack].values().len() {
            return Changed::NOTHING;
        }
        self.shown = Some(Shown { value, ..shown });
        self.in_values = true;
        Changed {
            value: true,
            ..Changed::NOTHING
        }
    }

    /// Enter: the value that is shown is typed next, or a group opens.
    ///
    /// Nothing when a search found nothing: the page still shows the value from
    /// before it, and nobody who reads "Nothing found" means that one.
    pub fn enter(&mut self) -> Entered {
        if !self.in_values {
            match self.at.map(|at| self.rows[at]) {
                None => return Entered::Stayed(Changed::NOTHING),
                Some(Row::Place(Place::Shelf(shelf))) => {
                    return Entered::Stayed(self.fold(shelf, !self.shelves.is_open(shelf)));
                }
                Some(_) => {}
            }
        }
        self.shown_key()
            .map_or(Entered::Stayed(Changed::NOTHING), Entered::Use)
    }

    /// The value on the right, by its names.
    #[must_use]
    pub fn shown_key(&self) -> Option<ValueKey> {
        let shown = self.shown?;
        let stored = &self.library.packs[shown.pack];
        Some(ValueKey {
            pack: stored.id.clone(),
            value: stored.values().get(shown.value)?.id.clone(),
        })
    }

    /// The value on the right as it would be typed now.
    #[must_use]
    pub fn shown_body(&self) -> Option<Cow<'_, ValueBody>> {
        let shown = self.shown?;
        let value = self.library.packs[shown.pack].values().get(shown.value)?;
        Some(value.definition.on(self.library.today))
    }

    /// The value on the right, whole, for its Copy button.
    #[must_use]
    pub fn shown_value(&self) -> Option<ShownValue> {
        let shown = self.shown?;
        let value = self.library.packs[shown.pack].values().get(shown.value)?;
        Some(ShownValue {
            key: self.shown_key()?,
            name: detail::value_name(value),
            definition: value.definition.clone(),
            on: self.library.today,
        })
    }

    /// The packs were read again. The search, what is shown and the open groups
    /// stay, as far as they are still there. `anew` draws the page also when the
    /// packs are the same - the windows speak another language now.
    pub fn read_again(&mut self, library: Library, anew: bool) -> Changed {
        if library == self.library && !anew {
            return Changed::NOTHING;
        }
        let was = self.shown.map(|shown| {
            let stored = &self.library.packs[shown.pack];
            let value = stored.values().get(shown.value);
            (stored.id.clone(), value.map(|value| value.id.clone()))
        });
        let mut page = Self::new(library, self.now.clone());
        if let Some((pack, value)) = was
            && let Some(pack) = page.library.position(&pack)
        {
            // The groups as the person left them, and not as a first visit has
            // them.
            page.shelves.open_as(&self.shelves);
            let value = value.and_then(|id| page.value_position(pack, &id));
            page.shown = Some(Shown {
                pack,
                value: value.unwrap_or(0),
            });
            page.list_again();
            page.in_values = self.in_values;
        }
        let shown = page.shown;
        page = page.with_query(self.query.as_str());
        // A search stands on what was shown, when it still finds it.
        let on = shown.and_then(|shown| {
            page.rows.iter().position(|row| match *row {
                Row::FoundValue { pack, value } => Shown { pack, value } == shown,
                Row::FoundPack(pack) => pack == shown.pack,
                _ => false,
            })
        });
        if let Some(row) = on {
            page.go_to(row);
        }
        *self = page;
        Changed::ALL
    }

    /// The shortcuts went on to another value, or another pack. "Recently used"
    /// stays as it was when the page opened: a list that put itself in another
    /// order would move the line under the mouse.
    pub fn told(&mut self, now: Now) -> Changed {
        if now == self.now {
            return Changed::NOTHING;
        }
        let list = now.pack != self.now.pack;
        self.now = now;
        Changed {
            list,
            page: false,
            value: true,
        }
    }
}

/// The packs used lately: the one in use, then those of the values chosen last.
fn lately(library: &Library, now: &Now) -> Vec<usize> {
    let ids = now
        .pack
        .iter()
        .chain(now.recent.iter().map(|recent| &recent.pack));
    let mut packs: Vec<usize> = Vec::new();
    for pack in ids.filter_map(|id| library.position(id)) {
        if packs.len() < LATELY && !packs.contains(&pack) {
            packs.push(pack);
        }
    }
    packs
}
