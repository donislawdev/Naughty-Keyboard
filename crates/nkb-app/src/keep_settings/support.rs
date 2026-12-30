//! Counting the use of the program until it asks for support, which it does once
//! (`D234`). What is enough is said in `nkb_core::support`.

use nkb_core::support::{Support, UseOfRun, UseSoFar};

use super::{Keeping, KeptSettings};
use crate::ports::{SettingChange, SettingsStore};

impl KeptSettings {
    /// Whether the program asks for support now (`D234`), and the answer is yes
    /// once in all its runs: it was used enough, and this is the program that wrote
    /// down first that it asks. Where that cannot be written it does not ask,
    /// because it would ask again at every start.
    pub fn asks_for_support(&mut self, store: &dyn SettingsStore) -> bool {
        let enough = matches!(
            self.settings.support,
            Some(Support::Counting(so_far)) if so_far.is_enough()
        );
        let saving = self.keeping == Keeping::Saving;
        if !enough || !saving {
            return false;
        }
        let first = store.save_first(&SettingChange::SupportAsked);
        // Asked by this program or by another one, there is nothing left to count.
        if first.is_ok() {
            self.apply(SettingChange::SupportAsked);
        }
        first == Ok(true)
    }

    pub(super) fn count(&mut self, run: UseOfRun) {
        let none = Support::Counting(UseSoFar::default());
        if let Support::Counting(so_far) = self.settings.support.get_or_insert(none) {
            *so_far = so_far.and(run);
        }
    }
}

#[cfg(test)]
mod tests {
    use nkb_core::calendar::Day;
    use nkb_core::support::{ENOUGH_DAYS, ENOUGH_VALUES};

    use super::super::tests::FakeStore;
    use super::*;
    use crate::ports::{SaveError, Settings, SettingsLoad};

    /// The program asks when it was used enough, once, and only when that
    /// could be written down - by this program, and not by one that was faster.
    #[test]
    fn it_asks_for_support_once_and_only_when_that_is_written_down() {
        let after = |values, days| {
            let use_so_far = UseSoFar {
                values,
                days,
                last_day: None,
            };
            FakeStore::loading(SettingsLoad::Read {
                settings: Settings {
                    support: Some(Support::Counting(use_so_far)),
                    ..Settings::default()
                },
                notes: Vec::new(),
            })
        };
        let asks = |store: &FakeStore| KeptSettings::open(store).0.asks_for_support(store);

        let store = after(ENOUGH_VALUES, ENOUGH_DAYS);
        let (mut kept, _) = KeptSettings::open(&store);
        assert!(kept.asks_for_support(&store));
        assert_eq!(store.saves(), [SettingChange::SupportAsked]);
        assert!(!kept.asks_for_support(&store), "asked twice");
        // Nothing is counted any more.
        let run = SettingChange::Used(UseOfRun::first(Day::UNIX_EPOCH));
        assert_eq!(kept.keep(&store, run), None);
        assert_eq!(store.saves().len(), 1);

        for (values, days) in [(ENOUGH_VALUES - 1, 400), (90_000, ENOUGH_DAYS - 1)] {
            let store = after(values, days);
            assert!(!asks(&store), "{values} values on {days} days");
            assert!(store.saves().is_empty());
        }
        let read_only = after(5000, 50).failing_with(SaveError::Unwritable);
        assert!(!asks(&read_only), "it would ask at every start");
        let slower = after(5000, 50).second();
        assert!(!asks(&slower), "another program asks");
        let new = FakeStore::loading(SettingsLoad::Absent);
        assert!(!asks(&new));
        assert!(new.saves().is_empty());
    }
}
