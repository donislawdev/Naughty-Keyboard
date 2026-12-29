//! What the page shows, line by line, for whatever draws it.
//!
//! Every function here reads and none changes anything: a window asks for the
//! parts it draws again after `Changed` named them.

use super::detail::{self, Detail, Sign, ValueLine};
use super::{Row, ValuesPage};
use crate::i18n::{self, ValuesLabel, values_count, values_label};
use crate::page::Head;
use crate::picker::haystack::words_of;
use crate::side_list::{Line, LineKind, Place};

impl ValuesPage {
    #[must_use]
    pub fn query(&self) -> &str {
        self.query.as_str()
    }

    /// How much a search found, or empty without one.
    #[must_use]
    pub fn found(&self) -> String {
        if !self.is_searching() {
            return String::new();
        }
        let answers = |row: &&Row| matches!(row, Row::FoundPack(_) | Row::FoundValue { .. });
        i18n::found_count(self.rows.iter().filter(answers).count())
    }

    /// Why there is nothing to list, when that is not the search.
    #[must_use]
    pub fn nothing(&self) -> &'static str {
        self.library.nothing.unwrap_or_default()
    }

    /// What the catalogue could not read.
    #[must_use]
    pub fn notes(&self) -> &[String] {
        &self.library.notes
    }

    #[must_use]
    pub fn in_values(&self) -> bool {
        self.in_values
    }

    #[must_use]
    pub fn lines(&self) -> Vec<Line> {
        let words = words_of(self.query.as_str());
        self.rows
            .iter()
            .map(|row| self.line(*row, &words))
            .collect()
    }

    /// `words` are those of the search, the same for every row.
    fn line(&self, row: Row, words: &[String]) -> Line {
        let line = match (row, &self.index) {
            (Row::Place(Place::Shelf(at)), _) => self.shelf_line(at),
            (Row::Place(Place::Thing { thing, .. }), _) => self.pack_line(thing),
            (Row::PacksHeading, _) => {
                Line::new(LineKind::Heading, values_label(ValuesLabel::Packs))
            }
            (Row::ValuesHeading(pack), _) => {
                Line::new(LineKind::Heading, &self.library.packs[pack].name)
            }
            (Row::FoundPack(pack), Some(index)) => index.pack_line(&self.library, pack, words),
            (Row::FoundValue { pack, value }, Some(index)) => {
                index.value_line((pack, value), words)
            }
            // A search has its index before it has a row.
            (Row::FoundPack(_) | Row::FoundValue { .. }, None) => Line::new(LineKind::Heading, ""),
        };
        let in_use = match row {
            Row::FoundPack(pack) => self.is_in_use(pack),
            _ => line.in_use,
        };
        Line { in_use, ..line }
    }

    fn is_in_use(&self, pack: usize) -> bool {
        self.now.pack.as_deref() == Some(self.library.packs[pack].id.as_str())
    }

    fn shelf_line(&self, at: usize) -> Line {
        let shelf = &self.shelves.all()[at];
        let open = self.shelves.is_open(at);
        // Closed, the group a person would look in says so for the pack.
        let holder = self.now.pack.as_deref().and_then(|id| {
            let pack = self.library.position(id)?;
            self.shelves.home_of(pack)
        });
        Line {
            trailing: values_count(ValuesLabel::PackCount, shelf.things.len()),
            icon: shelf.icon,
            in_use: !open && holder == Some(at),
            ..Line::new(LineKind::Group { open }, &shelf.name)
        }
    }

    fn pack_line(&self, pack: usize) -> Line {
        let stored = &self.library.packs[pack];
        Line {
            trailing: stored.pack.as_ref().map_or_else(
                || values_label(ValuesLabel::NotLoaded).to_owned(),
                |pack| pack.values.len().to_string(),
            ),
            in_use: self.is_in_use(pack),
            ..Line::new(LineKind::Thing { inside: true }, &stored.name)
        }
    }

    /// The line of what is shown on the right, when it is in the list.
    #[must_use]
    pub fn shown_row(&self) -> Option<usize> {
        let shown = self.shown?;
        let is_group = |at: &usize| matches!(self.rows[*at], Row::Place(Place::Shelf(_)));
        let is_it = |row: &Row| matches!(*row, Row::Place(Place::Thing { thing, .. }) if thing == shown.pack);
        // Whatever the arrows stand on is what is shown, a group aside.
        self.at
            .filter(|at| !is_group(at))
            .or_else(|| self.rows.iter().position(is_it))
    }

    /// The group the arrows stand on, when they stand on one.
    #[must_use]
    pub fn cursor_row(&self) -> Option<usize> {
        let at = self.at?;
        matches!(self.rows.get(at), Some(Row::Place(Place::Shelf(_)))).then_some(at)
    }

    /// Where the arrows stand in the list, for the window to bring into sight.
    #[must_use]
    pub fn at(&self) -> Option<usize> {
        self.at
    }

    #[must_use]
    pub fn head(&self) -> Head {
        self.shown.map_or_else(Head::default, |shown| {
            detail::head_of(&self.library.packs[shown.pack])
        })
    }

    /// The values of the pack that is shown.
    #[must_use]
    pub fn values(&self) -> Vec<ValueLine> {
        let Some(shown) = self.shown else {
            return Vec::new();
        };
        self.library.packs[shown.pack]
            .values()
            .iter()
            .map(|value| detail::value_line(value, &value.definition.on(self.library.today)))
            .collect()
    }

    /// Which of [`Self::values`] is chosen.
    #[must_use]
    pub fn value(&self) -> Option<usize> {
        self.shown.map(|shown| shown.value)
    }

    /// Which of [`Self::values`] the shortcut types next, when it is one of them.
    #[must_use]
    pub fn next_value(&self) -> Option<usize> {
        let shown = self.shown?;
        if !self.is_in_use(shown.pack) {
            return None;
        }
        self.value_position(shown.pack, self.now.next.as_deref()?)
    }

    #[must_use]
    pub fn detail(&self) -> Detail {
        let (Some(shown), Some(body)) = (self.shown, self.shown_body()) else {
            return Detail::default();
        };
        let stored = &self.library.packs[shown.pack];
        let (Some(pack), Some(value)) = (&stored.pack, stored.values().get(shown.value)) else {
            return Detail::default();
        };
        let next = self.next_value() == Some(shown.value);
        let keys = self.now.keys.as_deref();
        Detail {
            next,
            how: if next {
                i18n::how_next(keys, shown.value + 1 < pack.values.len())
            } else {
                i18n::how_then(keys)
            },
            next_now: if next { String::new() } else { self.next_now() },
            ..detail::detail_of(pack, value, &body)
        }
    }

    /// Which value the shortcut types next, for the side of one that is not it.
    fn next_now(&self) -> String {
        let named = || {
            let pack = self.library.position(self.now.pack.as_deref()?)?;
            let value = self.value_position(pack, self.now.next.as_deref()?)?;
            let stored = &self.library.packs[pack];
            let name = detail::value_name(&stored.values()[value]);
            Some(i18n::next_now(&name, &stored.name))
        };
        named().unwrap_or_else(|| {
            let none = if self.now.made {
                ValuesLabel::NextMade
            } else {
                ValuesLabel::NextNone
            };
            values_label(none).to_owned()
        })
    }

    #[must_use]
    pub fn signs(&self) -> Vec<Sign> {
        self.shown_body()
            .map_or_else(Vec::new, |body| detail::signs_of(&body))
    }
}
