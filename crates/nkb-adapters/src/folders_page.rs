//! The page of the folders packs come from besides the program (`D173`,
//! `D175`): a person's own and their team's, each with where it is, what is in
//! it and what can be done with it. No window is needed for any of it.
//!
//! # What is in a folder comes from the last look
//!
//! Looking reads a disk, and a team's folder on a share may take seconds to
//! answer, so a window looks on another thread and hands over what it found
//! ([`Held`]). Until it has, the folder says that it is being read.

use nkb_app::ports::{CatalogueSource, SourceSkipped};

use crate::catalogue::{FolderCatalogue, FolderHolds, PackFolders};
use crate::i18n::{self, FoldersLabel};

/// What the last look found in both folders, `None` in one that has not been
/// looked at since it was chosen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Held {
    pub own: Option<FolderHolds>,
    pub team: Option<FolderHolds>,
}

impl Held {
    #[must_use]
    pub fn of(catalogue: &FolderCatalogue) -> Self {
        Self {
            own: catalogue.holds_of(CatalogueSource::Own),
            team: catalogue.holds_of(CatalogueSource::Team),
        }
    }
}

/// One folder, ready to draw.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackPlace {
    /// Empty where there is none.
    pub path: String,
    /// What is in it, or why its packs are not in the list.
    pub state: String,
    /// The state is something a person has to do something about.
    pub fault: bool,
    /// What the button that opens it says.
    pub open: String,
    /// There is a folder to open.
    pub opens: bool,
    /// One was chosen, so there is something to stop using.
    pub chosen: bool,
}

/// The folder of a person's own packs. It is opened also while it is not there
/// yet: that makes it.
#[must_use]
pub fn own_place(folders: &PackFolders, held: Held) -> PackPlace {
    let source = CatalogueSource::Own;
    match folders.own() {
        Err(why) => nowhere(source, why),
        Ok(own) => PackPlace {
            path: i18n::shown_path(own),
            open: i18n::folders_label(if held.own == Some(skipped(SourceSkipped::Missing)) {
                FoldersLabel::CreateAndOpen
            } else {
                FoldersLabel::Open
            })
            .to_owned(),
            opens: true,
            ..found(source, held.own)
        },
    }
}

/// The folder of the team's packs.
#[must_use]
pub fn team_place(folders: &PackFolders, held: Held) -> PackPlace {
    let source = CatalogueSource::Team;
    match folders.team() {
        Err(why) => PackPlace {
            // A setting that could not be used is one a person can take away.
            chosen: why != SourceSkipped::NotSet,
            ..nowhere(source, why)
        },
        Ok(team) => PackPlace {
            path: i18n::shown_path(team),
            open: i18n::folders_label(FoldersLabel::Open).to_owned(),
            opens: !matches!(
                held.team,
                Some(FolderHolds::Skipped(
                    SourceSkipped::Missing | SourceSkipped::NotAFolder
                ))
            ),
            chosen: true,
            ..found(source, held.team)
        },
    }
}

const fn skipped(why: SourceSkipped) -> FolderHolds {
    FolderHolds::Skipped(why)
}

/// A folder there is none of, and why.
fn nowhere(source: CatalogueSource, why: SourceSkipped) -> PackPlace {
    found(source, Some(skipped(why)))
}

/// What a look found in a folder, or that it is being looked at.
fn found(source: CatalogueSource, holds: Option<FolderHolds>) -> PackPlace {
    let (state, fault) = holds.map_or_else(
        || (i18n::folders_label(FoldersLabel::Reading).to_owned(), false),
        |holds| i18n::folder_state(source, holds),
    );
    PackPlace {
        state,
        fault,
        ..PackPlace::default()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    const PACKS: FolderHolds = FolderHolds::Packs {
        count: 3,
        instead: 0,
        misnamed: 0,
    };

    fn folders(team: Result<&str, SourceSkipped>, own: Result<&str, SourceSkipped>) -> PackFolders {
        PackFolders::new(team.map(PathBuf::from), own.map(PathBuf::from))
    }

    #[test]
    fn a_folder_not_looked_at_yet_says_that_it_is_being_read_and_can_be_opened() {
        let both = folders(Ok("/team"), Ok("/own"));
        for place in [
            own_place(&both, Held::default()),
            team_place(&both, Held::default()),
        ] {
            assert_eq!(place.state, "Reading the folder...");
            assert!(!place.fault && place.opens, "{place:?}");
        }
    }

    #[test]
    fn the_own_folder_is_made_by_the_button_that_opens_it() {
        let both = folders(Err(SourceSkipped::NotSet), Ok("/own"));
        let missing = Held {
            own: Some(skipped(SourceSkipped::Missing)),
            team: None,
        };
        let place = own_place(&both, missing);
        assert_eq!(place.open, "Create and open");
        assert!(place.opens && !place.fault, "{place:?}");

        let made = Held {
            own: Some(PACKS),
            ..missing
        };
        assert_eq!(own_place(&both, made).open, "Open");
    }

    #[test]
    fn a_computer_with_no_place_for_settings_has_no_own_folder_to_open() {
        let place = own_place(
            &folders(Err(SourceSkipped::NotSet), Err(SourceSkipped::NoPlace)),
            Held::default(),
        );
        assert!(place.fault && !place.opens, "{place:?}");
        assert_eq!(place.path, "");
    }

    /// What can be done with the team's folder, for each thing a look finds.
    #[test]
    fn the_team_folder_opens_unless_there_is_none_to_open() {
        let set = folders(Ok("/team"), Ok("/own"));
        for (holds, opens) in [
            (PACKS, true),
            (skipped(SourceSkipped::Unreadable), true),
            (skipped(SourceSkipped::Unreachable), true),
            (skipped(SourceSkipped::TooManyFiles), true),
            (skipped(SourceSkipped::SameAsOwn), true),
            (skipped(SourceSkipped::Missing), false),
            (skipped(SourceSkipped::NotAFolder), false),
        ] {
            let held = Held {
                own: Some(PACKS),
                team: Some(holds),
            };
            let place = team_place(&set, held);
            assert_eq!(place.opens, opens, "{holds:?}");
            assert!(place.chosen, "{holds:?}: nothing to stop using");
        }
    }

    #[test]
    fn with_no_team_folder_there_is_nothing_to_stop_using_but_a_setting_that_is_no_use() {
        let own = Ok("/own");
        let none = team_place(&folders(Err(SourceSkipped::NotSet), own), Held::default());
        assert!(!none.chosen && !none.opens && !none.fault, "{none:?}");
        let unusable = team_place(
            &folders(Err(SourceSkipped::SettingUnusable), own),
            Held::default(),
        );
        assert!(
            unusable.chosen && !unusable.opens && unusable.fault,
            "{unusable:?}"
        );
    }
}
