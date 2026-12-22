//! The format of a pack file, asked from both sides: what is wrong with a file, and what it means.

use nkb_core::lint::LintProblem;
use nkb_core::pack::Pack;

/// Answers the questions that only a parsed pack file can answer.
///
/// # Why this is a port and not a function call
///
/// The layer above owns the order of the checks and the shape of the verdict.
/// The file format belongs one layer out: which parser, which syntax, and where
/// a line number comes from. Stating that boundary as a trait is what lets this
/// use case be exercised with no parser at all, and what keeps the dependency
/// arrow pointing one way rather than resting on somebody remembering it.
///
/// # Two directions, and they are not the same reading
///
/// Most of what follows exists to find fault: it reads a file AS WRITTEN,
/// including the parts a lenient reader would forgive, and returns problems
/// rather than a tidy model. [`PackFormat::parse`] is the other direction - it
/// reads a file AS MEANT and returns the pack.
///
/// ⚠️ Until 2026-09-08 this paragraph said the port does not return a pack, and
/// that was true of every method there was. Keeping the two directions in one
/// trait is deliberate: they are the same knowledge about the same file format,
/// and splitting them would mean two names for one boundary. What must not blur
/// is the order of use - a caller runs `check` first and refuses the pack on any
/// error, because `pack-format.md` 11 loads all of a pack or none of it.
pub trait PackFormat {
    /// Returns every problem the parsed file reveals.
    ///
    /// Reports all of them rather than the first, with the single exception of a
    /// file that does not parse - there is nothing to look inside, so that one
    /// problem comes back alone.
    ///
    /// `expected_id` is the identifier the pack was read under, which for every
    /// implementation of [`PackSource`](super::PackSource) that exists is the file name without its
    /// extension. The format requires a pack to declare that same identifier, so
    /// the check needs both halves - and only this layer knows the first one,
    /// while only the implementation below knows where in the file the second one
    /// is written. Splitting the rule between them would leave the line number
    /// behind, which is the difference between a report and a shrug.
    fn check(&self, text: &str, expected_id: &str) -> Vec<LintProblem>;

    /// Which pack this file translates, when it is a translation at all.
    ///
    /// Three answers rather than two, and the third is the reason this is not an
    /// `Option`. "Not a translation" and "a translation naming something that is
    /// not a pack identifier" send the layer above to do different things: the
    /// first means the translation rules do not apply, the second means they
    /// apply and cannot be run. An `Option` would render both as nothing and lose
    /// the second, which is exactly the silence the per file record exists for.
    fn translated_pack(&self, text: &str) -> TranslationTarget;

    /// The problems that only appear when the translation and the pack it
    /// translates are seen together.
    ///
    /// Takes both as text because the layer above holds no parser and the layer
    /// below holds no file system: one of them has to carry the bytes across, and
    /// text is what the source port already deals in.
    fn check_translation(&self, text: &str, translated: &str) -> TranslationCheck;

    /// The pack this file describes, or nothing when it describes none.
    ///
    /// # The other direction of the same format
    ///
    /// Every other method here exists to find fault. This one exists to obey,
    /// and the two must not be confused: `check` is deliberately suspicious and
    /// reads the file as written, while this reads the file as meant. Nothing
    /// here reports a problem and nothing here forgives one - a caller runs
    /// `check` first and refuses on any error, because `pack-format.md` 11 says
    /// a pack with one bad value out of thirty-four loads NOTHING.
    ///
    /// `None` means the text is not a pack file at all, which `E004` has already
    /// said. It is not the answer for a pack that is merely wrong somewhere:
    /// deciding that is the caller's job and it needs the codes, not a shrug.
    fn parse(&self, text: &str) -> Option<Pack>;

    /// The file a brand new pack starts from.
    ///
    /// # Why a template belongs behind the port that reads files
    ///
    /// The trait began as "questions only a parsed file can answer", and this is
    /// not a question. It is here anyway because it is the same knowledge from
    /// the other side: what a pack file looks like. Splitting it into a port of
    /// its own would put one method behind a second name for the same boundary,
    /// and the register of ports is a thing sessions read rather than a place to
    /// file every method separately.
    ///
    /// 🔴 What comes back has to pass [`PackFormat::check`]. There is no written
    /// specification of the format - a contributor meets it through this file and
    /// through the linter's verdict - so the two disagreeing is the two halves of
    /// the published contract disagreeing in front of a stranger.
    fn skeleton(&self, id: &str, today: Date) -> String;

    /// The same file, written the one way the format writes it.
    ///
    /// `None` when the text is not a pack file at all: there is nothing inside to
    /// put in order, and E004 already says so. Told apart from `Some(unchanged)`,
    /// which means the file was read and is already in shape.
    fn canonical(&self, text: &str) -> Option<String>;

    /// Whether two versions of a file would insert the same things.
    ///
    /// 🔴 The guard on the only write path in this tool that touches a file
    /// somebody else wrote. It is asked **after** formatting and **before**
    /// saving, so that a fault in the formatter becomes a refusal instead of a
    /// silently emptied pack. The pack it would damage first is the one made of
    /// characters nobody can see, where a lost escape leaves a value that still
    /// parses and no longer tests anything.
    fn same_insertions(&self, before: &str, after: &str) -> bool;
}

/// A calendar date as year, month and day, the way a pack file writes one.
///
/// A tuple rather than a type of its own, because the skeleton only writes it
/// into a file. The arithmetic a value of type `next-date` needs is done on a
/// [`Day`](nkb_core::calendar::Day), in the core.
pub type Date = (i32, u32, u32);

/// What a file's `translates` field points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranslationTarget {
    /// Not a translation: the file declares no `translates`.
    NotATranslation,
    /// A translation of the pack with this identifier, which is known to have the
    /// shape the format requires - so it may be looked for on a disk.
    ///
    /// 🔴 That guarantee is load bearing rather than tidy. A pack file comes from
    /// a stranger, and this identifier is joined to a directory to make a path.
    /// An implementation that returned raw text here would let a pack file reach
    /// outside the folder it lives in, so the shape is checked before the name
    /// leaves this port and never after.
    Pack(String),
    /// A translation whose `translates` names no pack: not text, or text outside
    /// the pack identifier alphabet. The rule about that has already been
    /// reported by [`PackFormat::check`]. Nothing here can be resolved.
    Unusable,
}

/// What came of comparing a translation against the pack it translates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranslationCheck {
    /// The two were compared. Whatever was wrong is in the list, and an empty
    /// list means the comparison happened and found nothing.
    Compared(Vec<LintProblem>),
    /// The pack being translated does not parse, so it holds no identifiers to
    /// compare against and nothing was compared.
    ///
    /// Told apart from `Compared(vec![])` on purpose: an empty comparison and an
    /// impossible one are the two answers this whole mechanism exists to keep
    /// apart. The problem is reported against **that** file when somebody lints
    /// it, not against this one.
    TranslatedPackDidNotParse,
}
