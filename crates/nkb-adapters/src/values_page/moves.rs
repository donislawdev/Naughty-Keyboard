//! What the arrow keys do on the page.

use super::{Row, Shown, ValuesPage};
use crate::page::{Changed, Step};
use crate::side_list::{Place, row_of_shelf};

impl ValuesPage {
    /// Moves, and shows what it came to.
    pub fn step(&mut self, step: Step) -> Changed {
        match step {
            Step::In => self.step_in(),
            Step::Out => self.step_out(),
            _ if self.in_values => self.step_in_values(step),
            _ => {
                let Some(row) = self.next_row(step) else {
                    return Changed::NOTHING;
                };
                self.go_to(row)
            }
        }
    }

    /// The row a move leads to, past the headings of a search.
    fn next_row(&self, step: Step) -> Option<usize> {
        let can = |row: &Row| !matches!(row, Row::PacksHeading | Row::ValuesHeading(_));
        let stops: Vec<usize> = (0..self.rows.len())
            .filter(|&at| can(&self.rows[at]))
            .collect();
        let last = stops.len().checked_sub(1)?;
        let here = self
            .at
            .and_then(|at| stops.iter().position(|&stop| stop == at));
        let to = here.map_or(0, |here| step.from(here, last));
        (Some(to) != here).then(|| stops[to])
    }

    /// The arrows stand on `row` now, and what it stands for is shown.
    pub(super) fn go_to(&mut self, row: usize) -> Changed {
        self.at = Some(row);
        let shown = match self.rows[row] {
            Row::Place(Place::Thing { thing: pack, .. }) | Row::FoundPack(pack) => {
                // The pack that is shown keeps its value, and the pack in use
                // opens where the shortcut stands in it.
                let of_pack = |shown: &Shown| shown.pack == pack;
                self.shown
                    .filter(of_pack)
                    .or_else(|| self.next_place().filter(of_pack))
                    .or(Some(Shown { pack, value: 0 }))
            }
            Row::FoundValue { pack, value } => Some(Shown { pack, value }),
            Row::Place(Place::Shelf(_)) | Row::PacksHeading | Row::ValuesHeading(_) => self.shown,
        };
        let page = shown.map(|shown| shown.pack) != self.shown.map(|shown| shown.pack);
        self.shown = shown;
        Changed {
            list: false,
            page,
            value: true,
        }
    }

    fn step_in_values(&mut self, step: Step) -> Changed {
        let Some(shown) = self.shown else {
            return Changed::NOTHING;
        };
        let count = self.library.packs[shown.pack].values().len();
        let Some(last) = count.checked_sub(1) else {
            return Changed::NOTHING;
        };
        let value = step.from(shown.value, last);
        if value == shown.value {
            return Changed::NOTHING;
        }
        self.pick_value(value)
    }

    fn step_in(&mut self) -> Changed {
        if self.in_values {
            return Changed::NOTHING;
        }
        if let Some(Row::Place(Place::Shelf(shelf))) = self.at.map(|at| self.rows[at]) {
            return if self.shelves.is_open(shelf) {
                self.step(Step::Down)
            } else {
                self.fold(shelf, true)
            };
        }
        let values = self
            .shown
            .map_or(0, |shown| self.library.packs[shown.pack].values().len());
        if values == 0 {
            return Changed::NOTHING;
        }
        self.in_values = true;
        Changed {
            value: true,
            ..Changed::NOTHING
        }
    }

    fn step_out(&mut self) -> Changed {
        if self.in_values {
            self.in_values = false;
            return Changed {
                value: true,
                ..Changed::NOTHING
            };
        }
        match self.at.map(|at| self.rows[at]) {
            Some(Row::Place(Place::Shelf(shelf))) => self.fold(shelf, false),
            Some(Row::Place(Place::Thing { shelf, .. })) => {
                row_of_shelf(&self.rows, shelf).map_or(Changed::NOTHING, |row| self.go_to(row))
            }
            _ => Changed::NOTHING,
        }
    }
}
