//! What a search on the page finds: packs, then values under the name of their
//! pack.
//!
//! Matched by the rules of `picker/haystack.rs`, and by what a value types too,
//! as its preview writes it - a tester who has "\u{200B}" in a bug report finds
//! the values that hold one. A line shows why it is listed: the letters are
//! marked in it, or it says that they are in its tags or its id.

use nkb_core::pack::Pack;

use super::Row;
use super::detail::{ValueLine, value_line};
use super::library::Library;
use crate::coded::found;
use crate::i18n;
use crate::picker::choices::{haystack_of, value_haystack_of};
use crate::picker::haystack::{Haystack, words_of};
use crate::side_list::{Line, LineKind};

/// What the packs are searched in, made once at the first letter: most visits to
/// the page never search. A value is kept with the line it is shown in, because
/// a search shows many at every letter.
#[derive(Debug, Clone)]
pub(super) struct Index {
    packs: Vec<(Haystack, Vec<(Haystack, ValueLine)>)>,
}

/// What was found, under its heading - and no heading where nothing was.
fn list_under(rows: &mut Vec<Row>, heading: Row, found: impl Iterator<Item = Row>) {
    let mut found = found.peekable();
    if found.peek().is_some() {
        rows.push(heading);
        rows.extend(found);
    }
}

impl Index {
    pub(super) fn of(library: &Library) -> Self {
        let values = |pack: &Pack| {
            pack.values
                .iter()
                .map(|value| {
                    let line = value_line(value, &value.definition.on(library.today));
                    (
                        value_haystack_of(pack, value).also_shown(&line.preview),
                        line,
                    )
                })
                .collect()
        };
        Self {
            packs: library
                .packs
                .iter()
                .map(|stored| match &stored.pack {
                    Some(pack) => (haystack_of(pack), values(pack)),
                    // The name is all the page knows of it, and the row shows it.
                    None => (Haystack::new(&[&stored.name], []), Vec::new()),
                })
                .collect(),
        }
    }

    /// The rows for `query`: the packs it is in, then the values, each group
    /// under the name of its pack.
    pub(super) fn rows(&self, query: &str) -> Vec<Row> {
        let words = words_of(query);
        let mut rows = Vec::new();
        let packs = self.packs.iter().enumerate();
        let found = packs.filter(|(_, (pack, _))| pack.matches(&words));
        list_under(
            &mut rows,
            Row::PacksHeading,
            found.map(|(at, _)| Row::FoundPack(at)),
        );
        for (pack, (_, values)) in self.packs.iter().enumerate() {
            let values = values.iter().enumerate();
            let found = values.filter(|(_, (haystack, _))| haystack.matches(&words));
            list_under(
                &mut rows,
                Row::ValuesHeading(pack),
                found.map(|(value, _)| Row::FoundValue { pack, value }),
            );
        }
        rows
    }

    /// A pack the search found, and why.
    pub(super) fn pack_line(&self, library: &Library, at: usize, query: &str) -> Line {
        let (stored, words) = (&library.packs[at], words_of(query));
        let mut line = Line::new(LineKind::Thing { inside: false }, &stored.name);
        line.name_marked = found(&line.name, &words);
        // The description is long, so it is shown where the letters are in it.
        let about = found(&stored.about, &words);
        if !about.is_empty() {
            line.below.clone_from(&stored.about);
            line.below_marked = about;
        }
        line.trailing = i18n::found_in(&self.packs[at].0.places(&words)).unwrap_or_default();
        line
    }

    /// A value the search found, and why.
    pub(super) fn value_line(&self, (at, value): (usize, usize), query: &str) -> Line {
        let words = words_of(query);
        let (haystack, shown) = &self.packs[at].1[value];
        let mut line = Line::new(LineKind::Thing { inside: false }, &shown.name);
        line.name_marked = found(&shown.name, &words);
        line.below_marked = found(&shown.preview, &words);
        line.below.clone_from(&shown.preview);
        line.sample = true;
        line.trailing = i18n::found_in(&haystack.places(&words)).unwrap_or_default();
        line
    }
}
