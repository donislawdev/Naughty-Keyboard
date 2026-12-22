//! Where pack files come from and where they are written: one file, a catalogue of them, and the sink.

use std::fmt;

/// Why a pack could not be provided. Carries no path and no free text, because
/// the layer that reports this decides how much to reveal to a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceError {
    /// Nothing to read at the requested location.
    NotFound,
    /// Present, but unreadable - permissions, a device error, a broken handle.
    Unreadable,
    /// Read, but not valid UTF-8, which the pack format requires.
    NotUtf8,
    /// Larger than [`PACK_FILE_LIMIT`], so refused before it was read in full
    /// (R06). Told apart from `Unreadable` because the repair differs: nothing is
    /// wrong with the permissions, the file is the problem.
    TooLarge,
}

/// The most bytes a pack file may hold, 4 MiB: the owner's choice of 2026-10-27
/// (R06), about 650 times the largest shipped pack and room for a literal value
/// of a million four-byte characters. A pack comes from a stranger (untouchable
/// rule 24), and without a limit a file of gigabytes is read whole into memory
/// before anything can look at it. The adapter reads at most one byte more than
/// this, so even a refusal costs no more than the limit.
pub const PACK_FILE_LIMIT: u64 = 4 * 1024 * 1024;

impl fmt::Display for SourceError {
    /// Deliberately terse and English-only: this is a developer-facing marker,
    /// not the text a user reads. User-visible wording is assembled one layer
    /// out, from translation keys.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let marker = match self {
            Self::NotFound => "not-found",
            Self::Unreadable => "unreadable",
            Self::NotUtf8 => "not-utf8",
            Self::TooLarge => "too-large",
        };
        f.write_str(marker)
    }
}

/// Supplies the raw text of a pack file.
///
/// Returns text rather than a parsed pack on purpose: parsing belongs to the
/// adapter that knows the file format, and a validator has to see the file as
/// it actually is - including the parts a lenient parser would forgive.
pub trait PackSource {
    /// Reads one pack by an identifier the implementation understands.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when the pack is missing, unreadable, or not
    /// valid UTF-8.
    fn read(&self, id: &str) -> Result<String, SourceError>;
}

/// A place that knows WHICH packs exist, not merely how to read one.
///
/// # Why this is a second trait rather than a method on [`PackSource`]
///
/// The two are different needs and only one of them is universal. `nkb lint` and
/// `nkb fmt` are handed a path and read exactly one file: they never ask what
/// else is around, and a source that could only be used by something able to
/// enumerate would be the wrong shape for them. `nkb packs` is the opposite: it
/// has no path at all and the enumeration IS the answer.
///
/// The supertrait says the part that is genuinely true - anything able to list
/// packs can also read one - without forcing the reverse.
pub trait PackCatalogue: PackSource {
    /// Every pack this catalogue holds, each once, with where it comes from,
    /// in a stable order.
    ///
    /// Stable rather than sorted-here, so that a source with a meaningful order
    /// of its own may keep it. What must not happen is the order changing
    /// between two runs over unchanged data: `nkb packs` output goes into other
    /// people's scripts, and a listing that shuffles turns a diff into noise.
    ///
    /// A pack that overrides another of the same identifier is listed once,
    /// as the one in use, and its [`PackOrigin`] names what it overrides
    /// (`pack-format.md` 12): a silent override would have the tester type
    /// other values than the ones they think they chose.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when the catalogue itself cannot be examined.
    /// A catalogue that is present and holds nothing returns an empty list,
    /// which is a different answer and is never folded into the error.
    fn list(&self) -> Result<Vec<Listed>, SourceError>;

    /// The pack of this identifier that is in use, with where it comes from,
    /// or `None` when no source holds one.
    ///
    /// The origin comes back even when the text does not, because the person
    /// told "could not be read" needs to know WHICH file: a pack in a folder
    /// that overrides a built-in one and cannot be read is not replaced by the
    /// built-in one behind it (`D173`).
    fn find(&self, id: &str) -> Option<Found>;

    /// Which of the sources described by `pack-format.md` 12 this stands for,
    /// and which ones were not consulted at all.
    ///
    /// 🔴 Here because untouchable rule 1 forbids the silence, not because a
    /// caller asked. The format defines THREE sources - built in, team, and the
    /// user's own - loaded in that order, with a later one overriding an earlier
    /// one by `pack.id`. A run that consults one of the three and prints a
    /// list looking exactly like a complete one is a run that did less than it
    /// appeared to, which is the one thing a run may never do.
    fn coverage(&self) -> CatalogueCoverage;
}

/// One pack a catalogue holds, by identifier, with where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    pub origin: PackOrigin,
}

/// A pack's text as the source in use gave it, with that source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub origin: PackOrigin,
    pub text: Result<String, SourceError>,
}

/// Where a pack in use comes from, and which sources below it hold a pack of
/// the same identifier that it is used instead of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackOrigin {
    pub source: CatalogueSource,
    /// The sources overridden, nearest first: an own pack over a team pack
    /// over a built-in one names the team folder, then the built-in packs.
    /// Empty when nothing is overridden.
    pub overrides: Vec<CatalogueSource>,
}

impl PackOrigin {
    /// A pack carried by the tool, overriding nothing - the only origin a
    /// built-in pack can have, since the built-in source is the first one.
    #[must_use]
    pub fn built_in() -> Self {
        Self {
            source: CatalogueSource::BuiltIn,
            overrides: Vec::new(),
        }
    }
}

/// The three places packs come from, and whether this run looked at them.
///
/// A pack the tool did not see is indistinguishable, in a listing, from a pack
/// that does not exist. This type is what lets the difference be printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueCoverage {
    /// Sources that were read, named by the format's own words.
    pub consulted: Vec<CatalogueSource>,
    /// Sources that were not, each with the reason - which is never "no reason".
    pub skipped: Vec<(CatalogueSource, SourceSkipped)>,
    /// Files in a folder that end in `.toml` and were passed over because
    /// their name is not a pack identifier (`pack-format.md` 7), as the folder
    /// gave the name. A pack file a person named `My Pack.toml` would otherwise
    /// vanish from every list with no word about why.
    pub misnamed: Vec<(CatalogueSource, String)>,
}

/// One of the three sources `pack-format.md` 12 defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogueSource {
    /// Delivered with the tool.
    BuiltIn,
    /// A folder named in settings, shared by a team.
    Team,
    /// The user's own folder.
    Own,
}

impl CatalogueSource {
    /// The stable word for machine readable output.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BuiltIn => "built-in",
            Self::Team => "team",
            Self::Own => "own",
        }
    }
}

/// Why a source was not read. Never a bare "no".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceSkipped {
    /// No folder is named for it: no `team-folder` in the settings file and no
    /// `--team-folder` on the command line.
    NotSet,
    /// The folder's setting is there and could not be used: the settings file
    /// is not one this version can read, or the key is not a full path to a
    /// folder. What exactly is said where the settings file is read.
    SettingUnusable,
    /// The tool has nowhere to look: the own folder lives beside the settings
    /// file, and the variable that places it is not set.
    NoPlace,
    /// Named, and nothing is there.
    Missing,
    /// Named, and it is a file rather than a folder.
    NotAFolder,
    /// There, and listing it failed - permissions, a device error.
    Unreadable,
    /// There, and it did not answer in time - a network share that stopped
    /// responding. Built-in and own packs are offered all the same.
    Unreachable,
    /// More pack files than a pack folder is allowed to hold, which says the
    /// folder is likely the wrong one - a repository's root, a drive.
    TooManyFiles,
    /// The team folder is the own folder, so it was read once, as the own one.
    SameAsOwn,
}

impl SourceSkipped {
    /// The stable marker for machine readable output.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotSet => "not-set",
            Self::SettingUnusable => "setting-unusable",
            Self::NoPlace => "no-place",
            Self::Missing => "missing",
            Self::NotAFolder => "not-a-folder",
            Self::Unreadable => "unreadable",
            Self::Unreachable => "unreachable",
            Self::TooManyFiles => "too-many-files",
            Self::SameAsOwn => "same-as-own",
        }
    }
}

/// Why a new pack file could not be written.
///
/// 🔴 `AlreadyExists` is the reason this port exists as its own thing rather
/// than a call to write a file. Nothing in this tool overwrites what it did not
/// create: a contributor with an hour of work in `locale-cz.toml` and a
/// half-remembered command has to get a refusal, not a fresh skeleton.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkError {
    /// Something is already at that name. Never overwritten, never appended to.
    AlreadyExists,
    /// The place cannot be written to: permissions, a missing folder, a device.
    Unwritable,
}

/// Writes pack files.
///
/// Separate from [`PackSource`] because the two carry opposite risks: reading a
/// pack that is not there costs a message, and writing over one that is costs
/// somebody's work.
///
/// # Two methods, because there are two kinds of write and only one is safe
///
/// [`PackSink::create`] refuses when the name is taken, and [`PackSink::replace`]
/// rewrites a file that is already there. They are separate names rather than a
/// flag on one, so that overwriting somebody's pack is something a caller has to
/// ask for by name and cannot reach by leaving a parameter at its default.
pub trait PackSink {
    /// Creates a pack file under this identifier, and refuses if one is there.
    ///
    /// # Errors
    ///
    /// Returns [`SinkError::AlreadyExists`] when the name is taken and
    /// [`SinkError::Unwritable`] when the write itself fails.
    ///
    /// 🔴 The check and the write are one operation for the implementation to
    /// make indivisible. Asking whether a file exists and then writing it is two
    /// operations with a gap in between, and something can arrive in that gap -
    /// the shape of race the architecture notes call TOCTOU.
    fn create(&self, id: &str, text: &str) -> Result<(), SinkError>;

    /// Rewrites a pack file that is already there.
    ///
    /// # Errors
    ///
    /// Returns [`SinkError::Unwritable`] when the write fails, and
    /// [`SinkError::AlreadyExists`] never - the file existing is the point here
    /// rather than the obstacle.
    ///
    /// 🔴 The write has to be atomic: content under a temporary name, then a
    /// rename into place. A formatter interrupted halfway through a plain write
    /// leaves a truncated pack that still looks like a pack, and the file it was
    /// rewriting is the only copy the contributor had.
    fn replace(&self, id: &str, text: &str) -> Result<(), SinkError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// The reason ports exist: a use case can be exercised with no file system.
    struct InMemory(HashMap<String, String>);

    impl PackSource for InMemory {
        fn read(&self, id: &str) -> Result<String, SourceError> {
            self.0.get(id).cloned().ok_or(SourceError::NotFound)
        }
    }

    #[test]
    fn a_port_can_be_satisfied_without_touching_a_disk() {
        let mut packs = HashMap::new();
        packs.insert("magic-values".to_owned(), "format = 1\n".to_owned());
        let source = InMemory(packs);

        assert_eq!(source.read("magic-values").as_deref(), Ok("format = 1\n"));
        assert_eq!(source.read("absent"), Err(SourceError::NotFound));
    }

    #[test]
    fn source_errors_render_as_stable_markers() {
        assert_eq!(SourceError::NotFound.to_string(), "not-found");
        assert_eq!(SourceError::NotUtf8.to_string(), "not-utf8");
        assert_eq!(SourceError::TooLarge.to_string(), "too-large");
    }
}
