//! The worker thread: shortcuts on one side, the palette's properties on the
//! other.
//!
//! # Why a thread at all
//!
//! `architektura.md` 6.5 is binding on two points and they pull in the same
//! direction. The main thread belongs to Slint, and a send takes seconds - a
//! hundred characters typed into somebody else's field one keystroke at a time.
//! Doing that on the main thread would freeze the palette for the whole
//! insertion, which is the one moment a tester is looking at it. And the
//! shortcut thread is never the main thread, because the message queue belongs
//! to whichever thread registered.
//!
//! So: this thread registers, waits, sends, and hands finished view data back.
//! Nothing here draws and nothing here holds a Slint component - only a
//! [`slint::Weak`], which is the one handle that may cross a thread boundary.
//!
//! # What the loop measurement changed here
//!
//! `tools/sonda-petla`, measured 2026-09-22 on both 1.17.1 and 1.18.1
//! (`slint.md` 1.9):
//!
//! - work handed to the event loop BEFORE `run()` is delivered once the loop
//!   starts. So this thread may start before the window is running and does not
//!   need a gate, a handshake or a first-view buffer. The first design had all
//!   three.
//! - 🔴 work handed to the loop AFTER it has quit returns `Ok(())` and the
//!   closure NEVER RUNS. That is the same shape as `eprintln!` with no handle
//!   (`slint.md` 2.17): a success returned for work nobody did. Nothing here may
//!   treat that `Ok` as proof that a tester saw anything.
//!
//! # Choosing another pack while the palette runs
//!
//! The main window runs on the main thread and the sequence lives here, so a
//! choice crosses as a [`Command`] on a channel. It is carried out BETWEEN
//! presses: the loop's `keep_going` answers no when a command waits,
//! `drive_sequence` returns, the pack is chosen and the loop is entered again
//! with the same shortcuts still registered. `keep_going` is asked only
//! between turns - never between a send and the drain after it - so a choice
//! made during a send waits for its end, and `W1` holds.
//!
//! ⚠️ A command is noticed at the end of the current wait, up to one `TICK`
//! later. A press that arrives after the command within that tick is still
//! answered with the pack it was pressed in, and the palette shows that value
//! under that pack's name before it shows the new one - late, never false.
//!
//! # A new shortcut: pause, change, resume (`D90`, `D235`)
//!
//! While a new shortcut is waited for the program's own are given back to the
//! system: a registered shortcut reaches no window at all, and pressed there it
//! would send a value into it. Three more commands carry that, on the same
//! channel as a pack choice and for the same reason - between presses, never
//! inside a send:
//!
//! - [`Command::Pause`] releases them and answers with the table that is changed
//!   ([`ShortcutsNews::GivenBack`]). In the answer rather than in a shared slot,
//!   so what is shown is never the table from before the last change.
//! - [`Command::Shortcut`] is one whole change, carried out HERE because the
//!   settings of the run live here (`D84`: one `KeptSettings` per run) and a
//!   save may take seconds: consider, a trial registration, save
//!   (`KeptSettings::change_shortcut`).
//! - [`Command::Resume`] takes the shortcuts again, computing the table from the
//!   settings with the same function the start uses - never from a table
//!   carried in the command - so what is registered is what the next start
//!   would register. The hint bar and the empty value band follow it.
//!
//! A default given back is no key to press, so nothing pauses for it, and what is
//! registered follows the change at once.
//!
//! Where a desktop holds the shortcuts and the person chooses them there, none of
//! this applies (`D145` point 70): giving them back would close the session, and
//! taking them again would ask the person a second time, with the window of the
//! system. So [`Command::Pause`] gives nothing back, [`Command::Resume`] does
//! nothing, and the page only shows what the desktop gave.
//! [`ShortcutsNews::Desktop`] follows the desktop's answer into an open window.
//!
//! While nothing is held this thread waits on the channel instead of on the
//! shortcuts. That is also where it goes when the shortcuts could not be
//! registered or their thread ended: a pack can still be chosen, and the next
//! `Resume` tries again.
//!
//! # Where the rest is
//!
//! This file is the loop: it waits, and hands on what the wait ended with.
//! What a command changes is in `worker`, the commands themselves in
//! `command`, the start in `start`, what a view holds and how it reaches the
//! window in `view`, and the shortcuts in `hold` and `taking`.
//!
//! # What this module deliberately does not do
//!
//! It does not make the palette refuse the keyboard focus. That runs on the main
//! thread, because only the main thread may touch the window, and it lives in
//! `focus`. What crosses between them is [`crate::focus::Standing`]: a sentence
//! saying the promise could not be kept, which this module reads again on every
//! view because it rebuilds the message band from scratch each time.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use nkb_adapters::{
    ClipboardDelivery, DirectInjection, EnglishReport, GlobalShortcuts, SystemClock,
    default_bindings, layout_character,
};
use nkb_app::advance_sequence::{InFlight, Ports};
use nkb_app::ports::Waiting;
use nkb_app::{Ended, Outcome, drive_sequence};
use slint::{ModelRc, SharedString, VecModel, Weak};

use crate::Palette;
use crate::clipboard::SystemClipboard;
use crate::focus::Standing;

mod aside;
mod command;
mod copy;
mod entry;
mod fault;
mod folders;
mod folds;
mod hold;
mod in_use;
mod links;
mod made;
mod memory;
mod presses;
mod recent;
mod settings;
mod start;
mod taking;
mod typed;
mod used;
mod view;
mod worker;

use aside::Question;
pub use command::{Command, MainNews, Tell, Told, wired};
use copy::show_copied;
pub use copy::{CopyButton, copy_command, label_copies};
pub use fault::{WorkerEnd, guarded};
pub use folders::{TeamChange, TeamFolderNews};
use folds::{Collapse, draw_toggle};
pub use folds::{
    label_shortcut_list, set_last_sent_open, start_shortcut_list, starts_compact, wire_folds,
    wire_shortcut_list,
};
use hold::Hold;
use in_use::publish;
pub use in_use::{InUse, InUseNow, in_use, in_use_now};
use links::ShortcutLink;
pub use links::wire_shortcut_links;
use presses::{PaletteShortcuts, between_presses};
use recent::{after_press, carry_out_noting, keep_recent, recall_recent};
pub use settings::SettingsNews;
use start::{Opened, open_first_pack};
pub use start::{PackAtStart, SettingsAtStart, Start};
pub use taking::ShortcutsNews;
use used::{Used, count_typed, keep_used};
use view::{
    Apart, ValueBand, apply_in_flight, apply_waiting, in_flight_view, show, shown, view_of,
    waiting_messages,
};
pub use view::{
    Legend, View, clearing_command, label_switches, legend, route_command, set_compact,
    show_clearing, show_legend, starts_clearing,
};
use worker::Worker;

/// How long one wait for a press lasts before the stop flag is read again.
///
/// It bounds how long the window can be closed before this thread notices, and
/// nothing else: a press arriving mid-tick is delivered immediately, because the
/// wait returns on the press rather than on the timeout.
const TICK: Duration = Duration::from_millis(100);

/// Runs until the flag is set, carrying out whatever `commands` brings between
/// presses.
///
/// Takes the pack by name rather than a loaded sequence, because the sequence
/// must live on this thread: it is the one gate over the sequence state
/// (`architektura.md` 6a) and it never crosses back.
pub fn drive(
    palette: &Weak<Palette>,
    stop: &Arc<AtomicBool>,
    commands: &Receiver<Command>,
    in_use: &InUse,
    start: Start,
    standing: &Standing,
) {
    // Created here, on the thread that uses it, and dropped with it - which is
    // when a Linux clipboard stops serving what it holds (`clipboard` says why).
    // Nothing connects until the first write, so a palette that never copies
    // never touches the clipboard at all.
    let clipboard = SystemClipboard::new();
    let by_clipboard = ClipboardDelivery::new(&clipboard);
    // `OBS-160`: a send that runs past the route's first report is drawn while
    // it goes. Called on THIS thread between two keys, so it only hands a
    // finished view to the main thread and returns.
    let on_the_way = |in_flight: InFlight| {
        let view = in_flight_view(&in_flight, standing);
        let _ = palette.upgrade_in_event_loop(move |palette| apply_in_flight(&palette, view));
    };
    // `D145` points 76 and 77: a press that stands on the window of the system says so in the
    // message band, takes the sentence down when the question is answered, and has the palette
    // off the top before the window opens and back on it after. Called on THIS thread, before
    // the first key, so it only hands finished work to the main thread.
    let question = Question::new(palette, standing);
    let on_waiting = |waiting: Waiting| question.on(waiting);
    let ports = Ports {
        direct: &DirectInjection,
        by_clipboard: &by_clipboard,
        keys: &DirectInjection,
        inspector: &DirectInjection,
        clipboard: &clipboard,
        report_text: &EnglishReport,
        progress: &on_the_way,
        waiting: &on_waiting,
        // The flag the palette sets when it closes: a send that is going stops before
        // its next key, and the worker it holds can be joined at once (R03).
        halt: stop,
    };

    let Start {
        pack,
        route,
        store,
        settings,
        tell,
    } = start;
    let Opened {
        sequence,
        pack,
        memory,
        said: mut opening,
    } = open_first_pack(&store, pack, settings);
    let bindings = memory.bindings.get();
    publish(in_use, &sequence, &bindings);
    recall_recent(&memory, in_use);
    let mut worker = Worker {
        sequence,
        pack,
        memory: &memory,
        hold: Hold::here(&GlobalShortcuts),
        ports: &ports,
        standing,
        defaults: default_bindings(),
        types: &layout_character,
        route: Some(route),
        collapse: Collapse::new(&memory),
        last_sent: None,
    };
    // With nothing registered the palette says why and stays up, and the
    // worker keeps serving the main window. Untouchable rule 1: a run that did
    // less than it promised says so, rather than looking alive.
    opening.extend(worker.take(bindings));
    // No legend: the main thread drew it from the same table before the
    // window was shown.
    show(palette, worker.view(opening, ValueBand::Keep, None));

    let main = MainThread {
        palette,
        stop,
        commands,
        in_use,
        tell,
        used: Used::default(),
    };
    while main.turn(&mut worker) {}
    // Before anything else: the shortcuts go back to the system. Holding them
    // after the palette is gone would take `Alt+Shift+N` away from whoever
    // wants it next.
    drop(worker);
    keep_recent(&memory, in_use);
    keep_used(&memory, &main.used);
}

/// Everything the worker shares with the main thread: what it hears there,
/// and where what it did goes back.
struct MainThread<'a> {
    palette: &'a Weak<Palette>,
    /// Set when the palette closes.
    stop: &'a AtomicBool,
    commands: &'a Receiver<Command>,
    in_use: &'a InUse,
    tell: Tell,
    used: Used,
}

impl MainThread<'_> {
    /// Waits for whatever comes next and deals with it. `false` once the
    /// palette is closing.
    fn turn(&self, worker: &mut Worker<'_>) -> bool {
        match self.wait(worker) {
            Next::Stop => return false,
            Next::Answered(lines) => {
                show(self.palette, worker.answered(lines));
                // The main window names the shortcut the desktop gave.
                self.publish(worker);
                self.tell_given(worker);
            }
            Next::Gone => {
                show(self.palette, worker.listener_gone());
                self.tell_given(worker);
            }
            Next::Command(command) => self.carry_out(worker, command),
        }
        true
    }

    /// Runs the shortcuts until something other than a press is next - or,
    /// with none held, waits for a command.
    fn wait(&self, worker: &mut Worker<'_>) -> Next {
        let Some(live) = worker.hold.live() else {
            return next_command(self.stop, self.commands, &mut || worker.hold.arrived());
        };
        // The worker's own switch, the one a click reaches as a command between
        // presses - reached through a closure because the loop below borrows
        // the sequence beside it.
        let on_toggle = || {
            if !presses::brought_back(self.palette) {
                draw_toggle(self.palette, worker.collapse.toggle());
            }
        };
        let on_open = || open_packs_later(self.palette);
        // A press for another pack, or one that types a value and may not go on
        // (`OBS-269`), waits as a command does, and is carried out as soon as
        // the wait ends.
        let pending = Cell::new(None);
        let later = |command| pending.set(Some(command));
        let shortcuts = PaletteShortcuts {
            inner: live,
            on_toggle: &on_toggle,
            on_open: &on_open,
            later: &later,
            make_way: &presses::make_way_for_a_value,
        };
        // Captured on every way in, because `drive_sequence` borrows the
        // sequence for the whole loop and the closure that builds each view
        // cannot reach it - and the pack or the table may have changed since
        // the last one.
        let pack_shown = shown(&worker.sequence, &worker.pack);
        let bindings = worker.memory.bindings.get();
        let standing = worker.standing;
        let last_sent = &mut worker.last_sent;
        let mut keep_going = || between_presses(self.stop, self.commands, &pending);
        let mut present = |outcome: Outcome| {
            // The main window marks the next value (UX2), and a press moves it.
            after_press(self.in_use, &outcome);
            count_typed(&self.used, &outcome, &SystemClock);
            (self.tell)(Told::Main(MainNews::InUse));
            show(
                self.palette,
                view_of(&outcome, &pack_shown, standing, &bindings),
            );
            if let Some(told) = typed::typed(&outcome) {
                (self.tell)(told);
            }
            if outcome.sent.is_some() {
                *last_sent = outcome.sent;
            }
        };
        let ended = drive_sequence(
            &shortcuts,
            &mut worker.sequence,
            worker.ports,
            TICK,
            &mut keep_going,
            &mut present,
        );
        // A command waits only when `keep_going` took one, which ends the loop
        // as `Stopped` - so the window is still up.
        match (pending.take(), ended) {
            (Some(command), _) => Next::Command(command),
            (None, Ended::Stopped) => Next::Stop,
            (None, Ended::ShortcutsGone) => Next::Gone,
        }
    }

    /// Carries out a command, and hands back what came of it.
    fn carry_out(&self, worker: &mut Worker<'_>, command: Command) {
        let carried = carry_out_noting(worker, self.in_use, command);
        if let Some(view) = carried.view {
            show(self.palette, view);
        }
        if let Some(toggled) = carried.toggled {
            draw_toggle(self.palette, toggled);
        }
        if let Some(told) = carried.told {
            (self.tell)(told);
        }
        // With the table in effect: a command may have changed it.
        self.publish(worker);
    }

    /// The slot the main window reads, as the worker stands now.
    fn publish(&self, worker: &Worker<'_>) {
        publish(self.in_use, &worker.sequence, &worker.memory.bindings.get());
        (self.tell)(Told::Main(MainNews::InUse));
    }

    /// Tells the page of the shortcuts what the desktop holds now, where a
    /// desktop holds them.
    fn tell_given(&self, worker: &Worker<'_>) {
        if let Some(told) = worker.given_news() {
            (self.tell)(told);
        }
    }
}

/// What one turn of the worker came to.
enum Next {
    /// The window is closing.
    Stop,
    /// The thread behind the shortcuts ended, so no press can arrive.
    Gone,
    /// Something the main thread asked for.
    Command(Command),
    /// The desktop has answered the shortcuts it was asked for, with the lines
    /// worth saying about it.
    Answered(Vec<String>),
}

/// Waits for a command while no shortcuts are held - nothing else can happen
/// then but the answer of a desktop that was asked for them, which `answered`
/// reads. The stop is read first, as in [`between_presses`].
fn next_command(
    stop: &AtomicBool,
    commands: &Receiver<Command>,
    answered: &mut dyn FnMut() -> Option<Vec<String>>,
) -> Next {
    loop {
        if stop.load(Ordering::Relaxed) {
            return Next::Stop;
        }
        if let Some(lines) = answered() {
            return Next::Answered(lines);
        }
        match commands.recv_timeout(TICK) {
            Ok(command) => return Next::Command(command),
            Err(RecvTimeoutError::Timeout) => {}
            // Nobody left to send, but the window is still up: the stop flag,
            // not this channel, says when it closes. Slept rather than asked
            // again at once, because a closed channel answers at once and the
            // wait would spin.
            Err(RecvTimeoutError::Disconnected) => std::thread::sleep(TICK),
        }
    }
}

/// Adds one line to the message band, below what is already there.
///
/// Below, not instead: a line about the settings must not take away "End of
/// pack" or the reason the last value was refused - nor the standing sentence,
/// which the last view already put in front. The next view rebuilds the band
/// as usual.
fn say_later(palette: &Weak<Palette>, line: String) {
    // Dropped for the reason `show` gives.
    let _ = palette.upgrade_in_event_loop(move |palette| say_now(&palette, line));
}

/// Adds one line to the message band, on the main thread - what `say_later`
/// hands over, and what the main window says about the keyboard focus.
pub fn say_now(palette: &Palette, line: String) {
    let mut lines: Vec<SharedString> = slint::Model::iter(&palette.get_messages()).collect();
    lines.push(line.into());
    palette.set_messages(ModelRc::new(VecModel::from(lines)));
}

/// Asks the main thread to open the main window.
///
/// Through the palette's own callback, the one a click on the pack's name will
/// use as well, so both ways in reach the same code on the main thread. Dropped
/// for the reason `show` gives.
fn open_packs_later(palette: &Weak<Palette>) {
    let _ = palette.upgrade_in_event_loop(|palette| palette.invoke_open_packs());
}

#[cfg(test)]
pub(crate) mod test_kit;

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::memory::Memory;
    use super::test_kit::{Registrar, Remembered, memory_over, no_layout, on, quiet};
    use super::*;
    use std::sync::mpsc;

    /// A worker on `whitespace` over `store` and `registrar`, holding the
    /// shortcuts of the defaults when `held`, handed to `test`. Its ports are
    /// the ones `drive` builds, so it stands in the same file.
    pub(super) fn with_worker<R>(
        store: &Remembered,
        registrar: &Registrar,
        held: bool,
        test: impl FnOnce(&mut Worker<'_>, &Memory<'_>) -> R,
    ) -> R {
        let memory = memory_over(store);
        let clipboard = SystemClipboard::new();
        let by_clipboard = ClipboardDelivery::new(&clipboard);
        let ports = Ports {
            direct: &DirectInjection,
            by_clipboard: &by_clipboard,
            keys: &DirectInjection,
            inspector: &DirectInjection,
            clipboard: &clipboard,
            report_text: &EnglishReport,
            progress: &|_| {},
            waiting: &|_| {},
            halt: &AtomicBool::new(false),
        };
        let standing = quiet();
        let mut worker = Worker {
            sequence: on("whitespace"),
            pack: String::from("whitespace"),
            memory: &memory,
            hold: Hold::new(registrar),
            ports: &ports,
            standing: &standing,
            defaults: nkb_adapters::default_bindings(),
            types: &no_layout,
            route: None,
            collapse: Collapse::new(&memory),
            last_sent: None,
        };
        if held {
            let lines = worker.take(memory.bindings.get());
            assert!(lines.is_empty(), "{lines:?}");
        }
        test(&mut worker, &memory)
    }

    /// While nothing is held the worker waits on the channel: a command
    /// wakes it, a closing window comes first, and a channel nobody sends on
    /// is not a reason to stop.
    #[test]
    fn with_nothing_held_a_command_wakes_the_worker_and_the_stop_comes_first() {
        let (send, commands) = mpsc::channel();
        let stop = AtomicBool::new(false);
        send.send(Command::Resume).expect("the receiver is alive");
        assert!(matches!(
            next_command(&stop, &commands, &mut || None),
            Next::Command(Command::Resume)
        ));

        send.send(Command::Resume).expect("the receiver is alive");
        stop.store(true, Ordering::Relaxed);
        assert!(matches!(
            next_command(&stop, &commands, &mut || None),
            Next::Stop
        ));
        assert_eq!(
            commands.try_recv(),
            Ok(Command::Resume),
            "a closing palette read a command"
        );

        drop(send);
        assert!(matches!(
            next_command(&stop, &commands, &mut || None),
            Next::Stop
        ));
    }
}
