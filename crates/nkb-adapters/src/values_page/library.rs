//! The packs as the page keeps them: what `list_packs` found, with the words that
//! come from a stranger made safe to show.
//!
//! Made on the thread that read the packs, so the window only draws. What a
//! value looks like is worked out when its pack is shown, not here - a hundred
//! packs hold thousands of values, and a person looks at one pack.

use nkb_app::browse_packs::{Listing, PackEntry};
use nkb_app::ports::{CatalogueSource, SourceError};
use nkb_core::calendar::Day;
use nkb_core::pack::{Pack, PackValue};
use nkb_core::text::{SHOWN_DESCRIPTION, SHOWN_NAME, shown_prose};

use crate::i18n::{self, ValuesLabel, values_label};

/// One pack of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Stored {
    pub(super) id: String,
    pub(super) name: String,
    /// What the pack is for, or - for one that does not load - why not.
    pub(super) about: String,
    pub(super) source: CatalogueSource,
    /// `None` for a pack that does not load.
    pub(super) pack: Option<Box<Pack>>,
}

impl Stored {
    pub(super) fn values(&self) -> &[PackValue] {
        self.pack.as_ref().map_or(&[], |pack| &pack.values)
    }
}

/// Every pack the page can show, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    pub(super) packs: Vec<Stored>,
    /// Why there is nothing to list.
    pub(super) nothing: Option<&'static str>,
    /// What the catalogue could not read, one sentence for each place.
    pub(super) notes: Vec<String>,
    /// The day a value with a date of its own is made for.
    pub(super) today: Day,
}

impl Library {
    /// The packs of `listing`, their dates worked out for `today`.
    #[must_use]
    pub fn of(listing: Result<Listing, SourceError>, today: Day, notes: Vec<String>) -> Self {
        let (packs, nothing) = match listing {
            Ok(listing) if listing.entries.is_empty() => (Vec::new(), Some(ValuesLabel::NoPacks)),
            Ok(listing) => (listing.entries.into_iter().map(stored).collect(), None),
            Err(_) => (Vec::new(), Some(ValuesLabel::ListUnavailable)),
        };
        Self {
            packs,
            nothing: nothing.map(values_label),
            notes,
            today,
        }
    }

    /// A page that is still waiting for its packs.
    #[must_use]
    pub fn being_read(today: Day) -> Self {
        Self {
            packs: Vec::new(),
            nothing: Some(values_label(ValuesLabel::Reading)),
            notes: Vec::new(),
            today,
        }
    }

    pub(super) fn position(&self, id: &str) -> Option<usize> {
        self.packs.iter().position(|pack| pack.id == id)
    }
}

/// Since packs come from folders (`D173`), every word of a pack is escaped and
/// cut: a direction override in a stranger's name cannot turn a row around, and
/// a description of megabytes, which `nkb lint` accepts, cannot freeze a window.
fn stored(entry: PackEntry) -> Stored {
    let source = entry.origin().source;
    let from = i18n::pack_source(entry.origin());
    let about = |said: String| match &from {
        Some(from) => format!("{from} {said}"),
        None => said,
    };
    match entry {
        PackEntry::Loaded { pack, .. } => Stored {
            id: pack.id.clone(),
            name: shown_prose(&pack.name, SHOWN_NAME),
            about: about(shown_prose(&pack.description, SHOWN_DESCRIPTION)),
            source,
            pack: Some(pack),
        },
        PackEntry::Refused { id, errors, .. } => Stored {
            name: id.clone(),
            about: about(i18n::pack_not_loaded(&id, Some(errors))),
            id,
            source,
            pack: None,
        },
        PackEntry::Unreadable { id, .. } => Stored {
            name: id.clone(),
            about: about(i18n::pack_not_loaded(&id, None)),
            id,
            source,
            pack: None,
        },
    }
}
