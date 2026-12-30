//! Reading the packs for the main window, on a helper thread.
//!
//! Every opening reads the catalogue afresh - every pack file of both folders,
//! checked and parsed - so a pack fixed on disk shows at the next one. A team
//! folder on a share that answers slowly makes that seconds, and read on the
//! main thread it froze every window of the program. So the packs are read on a
//! helper thread, and an opening waits for them [`LIST_WAIT`] at most: a list
//! read in time opens with the window, and a later one comes when it is read,
//! the window saying meanwhile in the place of its list that it reads.
//!
//! One read at a time ([`InFlight`]): an opening that finds a read still under
//! way waits for that one rather than start another beside it, so a folder on a
//! share that stopped answering holds one thread however often the window opens,
//! not one per opening. A read that ended while no window waited for it is
//! dropped, since an opening wants a fresh look at the folders. The exception is
//! a change of what is read - other folders, another language: the read under
//! way knows nothing of it, and is forgotten for one that does
//! ([`Reader::begin_anew`]).
//!
//! The same look says what each folder holds, for the page of the folders.

use std::cell::{Cell, RefCell};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::time::Duration;

use nkb_adapters::folders_page::Held;
use nkb_adapters::i18n;
use nkb_adapters::values_page::Library;
use nkb_adapters::{FolderHolds, PackFolders, SystemClock, TomlPackFormat};
use nkb_app::ports::{SourceError, SourceSkipped};
use nkb_app::{Clock, list_packs};

/// How long an opening waits for the packs before the window shows without its
/// list. The catalogue the program carries reads in about 7.5 ms in release
/// (`BL-2`, measured 2026-11-03), and folders on a local disk add little to it,
/// so a window that waits this long opens with its list. A tenth of a second is
/// about where a delay starts to be noticed - an estimate, not a measurement.
pub const LIST_WAIT: Duration = Duration::from_millis(100);

/// How the window reads its packs, kept from one opening to the next: a read
/// may outlive the opening it began for.
pub(super) struct Reader {
    /// How long an opening waits for its list: [`LIST_WAIT`], or what a test
    /// sets.
    wait: Cell<Duration>,
    in_flight: RefCell<InFlight<(Library, Held)>>,
}

impl Default for Reader {
    fn default() -> Self {
        Self {
            wait: Cell::new(LIST_WAIT),
            in_flight: RefCell::default(),
        }
    }
}

impl Reader {
    pub(super) fn set_wait(&self, wait: Duration) {
        self.wait.set(wait);
    }

    /// Begins a read of the packs in `folders` for an opening, or joins the one
    /// under way.
    pub(super) fn begin(&self, folders: &PackFolders) {
        self.in_flight.borrow_mut().join_or_start(|send| {
            let folders = folders.clone();
            std::thread::Builder::new()
                .name("nkb-pack-list".to_owned())
                .spawn(move || {
                    // What no window waits for is dropped (the module header).
                    let _ = send.send(look_into(&folders));
                })
                .is_ok()
        });
    }

    /// Begins a read that knows what has just changed.
    pub(super) fn begin_anew(&self, folders: &PackFolders) {
        *self.in_flight.borrow_mut() = InFlight::default();
        self.begin(folders);
    }

    /// What an opening shows: the packs, when they are read in time. `None`
    /// while they are still being read.
    pub(super) fn first(&self) -> Option<(Library, Held)> {
        self.take(self.wait.get())
    }

    /// The packs, when they have been read by now.
    pub(super) fn arrived(&self) -> Option<(Library, Held)> {
        self.take(Duration::ZERO)
    }

    fn take(&self, wait: Duration) -> Option<(Library, Held)> {
        match self.in_flight.borrow_mut().wait(wait) {
            Came::Read(found) => Some(found),
            // The thread ended without a list, or there was none to have: the
            // window says that the packs could not be read.
            Came::Lost => {
                let library = Library::of(
                    Err(SourceError::Unreadable),
                    SystemClock.today(),
                    Vec::new(),
                );
                let unread = Some(FolderHolds::Skipped(SourceSkipped::Unreadable));
                let held = Held {
                    own: unread,
                    team: unread,
                };
                Some((library, held))
            }
            Came::NotYet => None,
        }
    }
}

/// What one read brings, from a fresh look at the folders - what the helper
/// thread does.
fn look_into(folders: &PackFolders) -> (Library, Held) {
    let catalogue = folders.catalogue();
    let listing = list_packs(&catalogue, &TomlPackFormat);
    let notes = listing.as_ref().map_or_else(
        |_| Vec::new(),
        |listing| i18n::packs_left_out(&listing.coverage, folders),
    );
    let library = Library::of(listing, SystemClock.today(), notes);
    (library, Held::of(&catalogue))
}

/// The one read that may be under way (the module header): what it will send
/// comes in here.
struct InFlight<T>(Option<Receiver<T>>);

impl<T> Default for InFlight<T> {
    fn default() -> Self {
        Self(None)
    }
}

/// What came of waiting for the read under way.
#[derive(Debug, PartialEq, Eq)]
enum Came<T> {
    /// The read ended and brought this.
    Read(T),
    /// Nothing will come: the thread reading ended without a list - it
    /// panicked - or no read was under way.
    Lost,
    /// The read is still under way.
    NotYet,
}

impl<T> InFlight<T> {
    /// Makes sure a read is under way for an opening: the one that still is,
    /// or a new one that `start` begins, handed where to send what it reads.
    /// A read that ended while nobody waited for it is dropped first. None is
    /// under way when `start` could not begin one.
    fn join_or_start(&mut self, start: impl FnOnce(Sender<T>) -> bool) {
        let under_way = self
            .0
            .as_ref()
            .is_some_and(|read| matches!(read.try_recv(), Err(TryRecvError::Empty)));
        if !under_way {
            let (send, read) = mpsc::channel();
            self.0 = start(send).then_some(read);
        }
    }

    /// What came of the read under way, waiting `wait` for it at most. A read
    /// that came, or that nothing will come of, is no longer under way.
    fn wait(&mut self, wait: Duration) -> Came<T> {
        let Some(read) = &self.0 else {
            return Came::Lost;
        };
        let came = match read.recv_timeout(wait) {
            Ok(read) => Came::Read(read),
            Err(RecvTimeoutError::Disconnected) => Came::Lost,
            Err(RecvTimeoutError::Timeout) => return Came::NotYet,
        };
        self.0 = None;
        came
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::sync::mpsc::Sender;
    use std::time::Duration;

    use super::{Came, InFlight};

    /// A read begun and still under way: the sender it would send through,
    /// kept until the test sends - and the number of reads begun.
    #[derive(Default)]
    struct Reads {
        begun: Cell<u32>,
        sender: RefCell<Option<Sender<u32>>>,
    }

    impl Reads {
        fn begin(&self, send: Sender<u32>) -> bool {
            self.begun.set(self.begun.get() + 1);
            *self.sender.borrow_mut() = Some(send);
            true
        }

        /// Ends the read under way with `value` - whether one was under way
        /// and its value could go.
        fn end_with(&self, value: u32) -> bool {
            let sender = self.sender.borrow_mut().take();
            sender.is_some_and(|sender| sender.send(value).is_ok())
        }
    }

    #[test]
    fn an_opening_joins_the_read_under_way_rather_than_begin_another() {
        let reads = Reads::default();
        let mut in_flight = InFlight::default();
        in_flight.join_or_start(|send| reads.begin(send));
        assert_eq!(in_flight.wait(Duration::ZERO), Came::NotYet);

        // The window closed and opened again while the folder still answers.
        in_flight.join_or_start(|send| reads.begin(send));
        assert_eq!(reads.begun.get(), 1, "a second read beside the first");

        assert!(reads.end_with(7));
        assert_eq!(in_flight.wait(Duration::ZERO), Came::Read(7));
        assert_eq!(
            in_flight.wait(Duration::ZERO),
            Came::Lost,
            "a read taken is no longer under way"
        );
    }

    #[test]
    fn a_read_that_ended_while_nobody_waited_is_dropped_for_a_fresh_one() {
        let reads = Reads::default();
        let mut in_flight = InFlight::default();
        in_flight.join_or_start(|send| reads.begin(send));
        // Read to the end after its window closed.
        assert!(reads.end_with(1));

        in_flight.join_or_start(|send| reads.begin(send));
        assert_eq!(reads.begun.get(), 2, "the next opening looks afresh");
        assert!(reads.end_with(2));
        assert_eq!(in_flight.wait(Duration::ZERO), Came::Read(2));
    }

    #[test]
    fn a_read_that_brings_nothing_is_lost_and_the_next_opening_begins_anew() {
        let reads = Reads::default();
        let mut in_flight = InFlight::default();
        // The thread ended without sending: it panicked.
        in_flight.join_or_start(|send| {
            drop(send);
            true
        });
        assert_eq!(in_flight.wait(Duration::ZERO), Came::Lost);

        in_flight.join_or_start(|send| reads.begin(send));
        assert_eq!(reads.begun.get(), 1);

        // No thread to read on: nothing is under way.
        let mut none_begun = InFlight::<u32>::default();
        none_begun.join_or_start(|_| false);
        assert_eq!(none_begun.wait(Duration::ZERO), Came::Lost);
    }
}
