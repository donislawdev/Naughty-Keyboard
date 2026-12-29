//! The table `[support]` of the settings file (`D234`): how much the program was
//! used while it has not asked for support yet, and that it has asked after that.
//!
//! The one table a save writes more than one key of. The numbers belong together,
//! and what is written is not a value the caller holds: another program may have
//! counted since this one read the file, so a run is ADDED to what the file says
//! at the save, which the caller has a turn for (`SettingsFile::save_first`).

use nkb_app::SettingsNote;
use nkb_core::boundary::parse_day;
use nkb_core::calendar::Day;
use nkb_core::support::{Support, UseOfRun, UseSoFar};
use toml_edit::{DocumentMut, Item, Value};

use super::change::{put, take_out};
use super::read::{Reading, settings_of};

const TABLE: &str = "support";
const ASKED: &str = "asked";
const VALUES: &str = "values";
const DAYS: &str = "days";
const LAST_DAY: &str = "last-day";

/// Reads one key. `false` for a key this version does not know.
///
/// A number that does not read is taken as none, so the count starts again there,
/// and the note says so. The other two keys keep what they say.
pub(super) fn support_key(reading: &mut Reading, key: &str, item: &Item) -> bool {
    match key {
        ASKED => {
            if reading.true_or_false("support.asked", item) == Some(true) {
                reading.settings.support = Some(Support::Asked);
            }
        }
        VALUES => count(reading, "support.values", item, |so_far, read| {
            so_far.values = read;
        }),
        DAYS => count(reading, "support.days", item, |so_far, read| {
            so_far.days = read;
        }),
        LAST_DAY => match item.as_str().and_then(parse_day) {
            Some(day) => so_far(reading, |so_far| so_far.last_day = Some(day)),
            None => not_a_count(reading, "support.last-day"),
        },
        _ => return false,
    }
    true
}

fn count(reading: &mut Reading, key: &str, item: &Item, keep: fn(&mut UseSoFar, u32)) {
    match item.as_integer().and_then(|read| u32::try_from(read).ok()) {
        Some(read) => so_far(reading, |so_far| keep(so_far, read)),
        None => not_a_count(reading, key),
    }
}

/// Notes a part of the count. Not after the program has asked, wherever that key
/// stands in the table.
fn so_far(reading: &mut Reading, keep: impl FnOnce(&mut UseSoFar)) {
    let none = Support::Counting(UseSoFar::default());
    if let Support::Counting(so_far) = reading.settings.support.get_or_insert(none) {
        keep(so_far);
    }
}

fn not_a_count(reading: &mut Reading, key: &str) {
    reading.notes.push(SettingsNote::NotACount {
        key: key.to_owned(),
    });
}

/// Adds a run to the count the document holds. `false` once the program has
/// asked: there is nothing left to count for.
pub(super) fn add_run(document: &mut DocumentMut, run: UseOfRun) -> bool {
    let before = match settings_of(document).0.support {
        Some(Support::Asked) => return false,
        Some(Support::Counting(so_far)) => so_far,
        None => UseSoFar::default(),
    };
    let now = before.and(run);
    put(document, TABLE, VALUES, i64::from(now.values).into());
    put(document, TABLE, DAYS, i64::from(now.days).into());
    if let Some(day) = now.last_day {
        put(document, TABLE, LAST_DAY, Value::from(written(day)));
    }
    true
}

/// Says that the program has asked, and forgets the count, which was for that
/// alone. `false` when it says so already: another program was first.
pub(super) fn set_asked(document: &mut DocumentMut) -> bool {
    if settings_of(document).0.support == Some(Support::Asked) {
        return false;
    }
    put(document, TABLE, ASKED, Value::from(true));
    for key in [VALUES, DAYS, LAST_DAY] {
        take_out(document, TABLE, key);
    }
    true
}

/// A day as [`parse_day`] reads it.
fn written(day: Day) -> String {
    let (year, month, day) = day.civil();
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use nkb_app::{SaveError, SettingChange, SettingsStore as _};
    use proptest::prelude::*;

    use super::*;
    use crate::settings_file::test_kit::{Scratch, read};

    /// 2026-12-29.
    const TODAY: Day = Day::from_days_since_1970(20_816);

    fn used(times: u32) -> SettingChange {
        let run = (1..times).fold(UseOfRun::first(TODAY), |run, _| run.and_one(TODAY));
        SettingChange::Used(run)
    }

    #[test]
    fn a_run_is_added_to_what_the_file_says_now() {
        let scratch = Scratch::new("support-run");
        let store = scratch.store();
        assert_eq!(store.save(&used(3)), Ok(()));
        assert_eq!(
            scratch.text(),
            "schema = 1\n\n[support]\nvalues = 3\ndays = 1\nlast-day = \"2026-12-29\"\n"
        );
        // Another program closes, which read the file before this save.
        assert_eq!(scratch.store().save(&used(4)), Ok(()));
        assert_eq!(
            read(&store).0.support,
            Some(Support::Counting(UseSoFar {
                values: 7,
                days: 1,
                last_day: Some(TODAY),
            }))
        );
        assert!(scratch.leftovers().is_empty(), "{:?}", scratch.leftovers());
    }

    /// Two programs that start together both see that it is time, and one of them
    /// asks. After that nothing is counted, and what was counted is gone.
    #[test]
    fn only_one_program_is_the_first_to_ask_and_the_count_goes() {
        let scratch = Scratch::new("support-asked");
        let store = scratch.store();
        scratch.write("schema = 1\n\n# mine\n[support]\nvalues = 1200 # many\ndays = 11\nlast-day = \"2026-12-28\"\nlater = 1\n");
        let asks = |store: &crate::SettingsFile| store.save_first(&SettingChange::SupportAsked);
        assert_eq!(asks(&store), Ok(true));
        assert_eq!(asks(&scratch.store()), Ok(false), "the other program");
        let text = scratch.text();
        assert!(text.contains("asked = true"), "{text}");
        assert!(
            text.contains("later = 1") && text.contains("# mine"),
            "{text}"
        );
        for gone in ["values", "days", "last-day"] {
            assert!(!text.contains(gone), "{gone} is left in {text}");
        }
        assert_eq!(read(&store).0.support, Some(Support::Asked));

        assert_eq!(store.save_first(&used(5)), Ok(false), "still counting");
        assert_eq!(scratch.text(), text);
    }

    #[test]
    fn a_file_that_cannot_be_used_does_not_let_the_program_ask() {
        let scratch = Scratch::new("support-damaged");
        scratch.write("schema = 1\n[support\n");
        let answer = scratch.store().save_first(&SettingChange::SupportAsked);
        assert!(matches!(answer, Err(SaveError::Unusable(_))), "{answer:?}");
        assert_eq!(scratch.text(), "schema = 1\n[support\n");
    }

    #[test]
    fn what_a_hand_wrote_there_is_named_and_the_rest_is_kept() {
        let scratch = Scratch::new("support-hand");
        scratch.write("schema = 1\n[support]\nvalues = -5\ndays = 4\nlast-day = \"2026-02-31\"\nasked = false\nshown = 1\n");
        let (settings, notes) = read(&scratch.store());
        assert_eq!(
            settings.support,
            Some(Support::Counting(UseSoFar {
                days: 4,
                ..UseSoFar::default()
            }))
        );
        let named = |key: &str| SettingsNote::NotACount {
            key: key.to_owned(),
        };
        assert_eq!(
            notes,
            [
                named("support.values"),
                named("support.last-day"),
                SettingsNote::UnknownKeys {
                    keys: vec![String::from("support.shown")]
                },
            ]
        );
        // The next run writes numbers there again.
        assert_eq!(scratch.store().save(&used(2)), Ok(()));
        let (settings, notes) = read(&scratch.store());
        assert_eq!(
            settings.support,
            Some(Support::Counting(UseSoFar {
                values: 2,
                days: 5,
                last_day: Some(TODAY),
            }))
        );
        assert_eq!(notes.len(), 1, "{notes:?}");
    }

    proptest! {
        /// Whatever stands in the table, the file is read, a run can be added to
        /// it, and it reads again. Only `asked = true` stops the count.
        #[test]
        fn no_table_stops_the_file_from_being_used(
            values in "[-+]?[0-9]{1,22}|true|\"[a-z0-9-]{0,12}\"|\\[1, 2\\]",
            day in "\"[0-9]{4}-[0-9]{2}-[0-9]{2}\"|\"[ -!#-\\[\\]-~]{0,16}\"|7",
            asked in "true|false|1",
        ) {
            let text = format!("[support]\nvalues = {values}\nlast-day = {day}\nasked = {asked}\n");
            let Ok(mut document) = text.parse::<DocumentMut>() else {
                // A number too large for the format is refused by the parser, which
                // is an answer of its own (`SettingsUnusable::NotToml`).
                return Ok(());
            };
            let added = add_run(&mut document, UseOfRun::first(TODAY));
            prop_assert_eq!(added, asked != "true");
            let (settings, _) = settings_of(&document);
            match settings.support {
                Some(Support::Asked) => prop_assert_eq!(asked, "true"),
                Some(Support::Counting(so_far)) => {
                    prop_assert!(so_far.values >= 1 && so_far.days <= 1);
                    prop_assert_eq!(so_far.last_day, Some(TODAY));
                }
                None => prop_assert!(false, "nothing was counted"),
            }
        }
    }
}
