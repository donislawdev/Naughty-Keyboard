//! The words this layer needs from outside, in the two places where a text is what it hands on.

use nkb_core::boundary::{FieldRule, MadeValue};
use nkb_core::report::ReportBlock;

/// Turns the facts of a report block into the text a tester pastes.
///
/// # Why text is a port here and nowhere else in `app`
///
/// Everywhere else `app` returns keys and facts, and the surface that shows them
/// turns them into words (untouchable rule 9). The report block is the one case
/// where the WORDS are the payload of an effect `app` performs: they go into the
/// clipboard, not onto a screen, and the use case must know whether that worked.
/// So the words come in through a port, and the adapter behind it holds them -
/// the same shape `nkb session export` will need for its Markdown, which is the
/// second case `architektura.md` 8 asks for before a seam is cut.
pub trait ReportText {
    /// The block, ready to paste.
    fn report_text(&self, block: &ReportBlock) -> String;
}

/// The words of the values made for a rule of a field - a limit on length, a
/// range of numbers, a range of days (`D178`, `D217`): the name of the set, and
/// of each value what it is called, what it breaks and what to expect.
///
/// # Why text is a port here as well
///
/// The palette holds the values made for a rule the way it holds a pack, and
/// a pack carries its own prose - the name the palette draws, the two
/// sentences a report block quotes. For a pack that prose comes out of a file.
/// For a made set somebody has to write it, and words are never written in
/// `app` (untouchable rule 9), so they come in here. English always, as a
/// pack's prose is: the adapter says why.
pub trait BoundaryText {
    /// What the set is called, where a pack would have its name.
    fn set_name(&self, rule: FieldRule) -> String;
    fn value_name(&self, value: &MadeValue) -> String;
    /// What mishandling this value shows.
    fn breaks(&self, value: &MadeValue) -> String;
    /// What a field that keeps to `rule` does with this value.
    fn expected(&self, rule: FieldRule, value: &MadeValue) -> String;
}
