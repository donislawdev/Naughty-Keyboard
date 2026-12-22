//! What the tests of the picker's parts share: the shipped packs listed, keys
//! pressed one by one, and rows looked up.

#![allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]

use nkb_app::browse_packs::{Listing, PackEntry, list_packs};
use nkb_app::ports::{CatalogueCoverage, CatalogueSource, SourceError};
use nkb_core::calendar::Day;
use nkb_core::identity::ValueKey;

use super::{PackPicker, Row, RowKind};
use crate::query::KeyPress;
use crate::{BuiltInCatalogue, TomlPackFormat};

/// 2026-10-15, so that a `next-date` value previews the same in every run.
pub(super) const TODAY: Day = Day::from_days_since_1970(20_741);

pub(super) fn key(text: &str) -> KeyPress<'_> {
    KeyPress {
        text,
        control: false,
        alt: false,
        meta: false,
    }
}

pub(super) fn type_in(picker: &mut PackPicker, text: &str) {
    for character in text.chars() {
        let typed = character.to_string();
        picker.press(key(&typed));
    }
}

pub(super) fn listing() -> Listing {
    list_packs(&BuiltInCatalogue::new(), &TomlPackFormat).expect("the built-in catalogue must list")
}

pub(super) fn shipped(in_use: Option<&str>) -> PackPicker {
    PackPicker::new(Ok(listing()), TODAY, in_use, None)
}

/// The id of value `index` (from 1) of a shipped pack.
pub(super) fn value_id(pack: &str, index: usize) -> String {
    listing()
        .entries
        .iter()
        .find_map(|entry| match entry {
            PackEntry::Loaded { pack: loaded, .. } if loaded.id == pack => {
                Some(loaded.values[index - 1].id.clone())
            }
            _ => None,
        })
        .expect("the shipped pack exists")
}

/// Three loaded packs and two that are not, in catalogue order, nothing in
/// use - so the list is the packs section alone.
pub(super) fn mixed() -> PackPicker {
    let mut entries: Vec<PackEntry> = listing()
        .entries
        .into_iter()
        .filter(|entry| ["whitespace", "unicode-text", "numbers-extreme"].contains(&entry.id()))
        .collect();
    entries.insert(
        1,
        PackEntry::Refused {
            id: String::from("broken"),
            errors: 3,
            origin: nkb_app::PackOrigin::built_in(),
        },
    );
    entries.push(PackEntry::Unreadable {
        id: String::from("gone"),
        reason: SourceError::Unreadable,
        origin: nkb_app::PackOrigin::built_in(),
    });
    PackPicker::new(
        Ok(Listing {
            entries,
            coverage: CatalogueCoverage {
                consulted: vec![CatalogueSource::BuiltIn],
                skipped: Vec::new(),
                misnamed: Vec::new(),
            },
        }),
        TODAY,
        None,
        None,
    )
}

pub(super) fn of_kind(picker: &PackPicker, kind: RowKind) -> Vec<Row> {
    picker
        .rows()
        .into_iter()
        .filter(|row| row.kind == kind)
        .collect()
}

pub(super) fn selected_row(picker: &PackPicker) -> Row {
    picker.rows()[picker.selected().expect("a row is selected")].clone()
}

pub(super) fn recent_key(pack: &str, value: &str) -> ValueKey {
    ValueKey {
        pack: pack.to_owned(),
        value: value.to_owned(),
    }
}
