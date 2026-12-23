//! The markers beside a value: one word each, for what is worth knowing about it
//! beyond its name and its size. The `bool` says whether the word is a risk.

use nkb_adapters::i18n::{self, PaletteLabel};
use nkb_app::advance_sequence::{InFlight, RuleSide, Sent};
use nkb_core::pack::PairHalf;
use nkb_core::report::Arrival;

/// The markers of the value the next press sends: the one risk known before a
/// send, then which side of its rule a made value is on (`D178`) and which
/// half of a pair it is (`pack-format.md` 9, `OBS-181`).
/// Warnings, `cleared first` and the rest are about a delivery that has not
/// happened, so they wait for the band of the value that went out.
pub(super) fn next_markers(
    offensive: bool,
    side: Option<RuleSide>,
    halves: &[PairHalf],
) -> Vec<(String, bool)> {
    let mut markers = Vec::new();
    if offensive {
        markers.push((i18n::label(PaletteLabel::Offensive).to_owned(), true));
    }
    markers.extend(side_marker(side));
    // Not a risk: a pair is how the pack meant the value to be typed.
    markers.extend(
        halves
            .iter()
            .map(|half| (i18n::pair_half(*half).to_owned(), false)),
    );
    markers
}

/// The markers a value earns before it is in: the two that are facts about
/// the value. `cleared first`, `interrupted` and `on the clipboard` are facts
/// about the delivery, and the delivery is not over.
pub(in crate::live) fn markers_in_flight(in_flight: &InFlight) -> Vec<(String, bool)> {
    let mut markers = Vec::new();
    if in_flight.offensive {
        markers.push((i18n::label(PaletteLabel::Offensive).to_owned(), true));
    }
    if in_flight.facts.warnings > 0 {
        markers.push((i18n::warnings(in_flight.facts.warnings), true));
    }
    markers
}

/// What is worth knowing about the value beyond its name and its size.
///
/// Order is fixed rather than sorted: the risk comes first because it is the one
/// a tester must not miss, `product-spec.md` 10.2.
pub(in crate::live) fn markers_of(sent: &Sent) -> Vec<(String, bool)> {
    let mut markers = Vec::new();
    if sent.offensive {
        markers.push((i18n::label(PaletteLabel::Offensive).to_owned(), true));
    }
    // A risk, right after the other one: the preview and the counts above are
    // the WHOLE value, and the field holds only part of it (`OBS-126`), or an
    // unknown part, with more perhaps on its way (`D158`).
    if matches!(
        sent.arrival,
        Arrival::Interrupted { .. } | Arrival::InFlight { .. }
    ) {
        markers.push((i18n::label(PaletteLabel::Interrupted).to_owned(), true));
    }
    markers.extend(side_marker(sent.side));
    if sent.facts.warnings > 0 {
        markers.push((i18n::warnings(sent.facts.warnings), true));
    }
    if sent.cleared {
        markers.push((i18n::label(PaletteLabel::Cleared).to_owned(), false));
    }
    // Never beside `cleared first`: the clipboard route presses nothing, so it
    // clears nothing. It answers the same question from the other side - what
    // is in the field is what the tester pasted.
    if sent.arrival == Arrival::OnClipboard {
        markers.push((i18n::label(PaletteLabel::OnClipboard).to_owned(), false));
    }
    markers
}

/// Which side of its rule a value made for one is on, as a marker. Not a risk
/// on any side: outside the limit is what the value is for, and the
/// field refusing it is the test passing.
fn side_marker(side: Option<RuleSide>) -> Option<(String, bool)> {
    side.map(|side| (i18n::rule_side(side).to_owned(), false))
}
