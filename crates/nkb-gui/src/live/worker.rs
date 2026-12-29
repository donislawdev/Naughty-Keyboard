//! What the worker owns, and what each command changes in it.
//!
//! The loop in `live.rs` waits, and this is what it waits for: every command
//! of the main thread is carried out here, between presses, and comes back as
//! what to draw and what to tell. Nothing in this module waits or draws, so a
//! test carries a command out and reads what came of it.
//!
//! [`Worker::carry_out`] is a table: one line for each command, and the work
//! in a method that stands with its subject - taking the shortcuts in
//! `taking`, copying in `copy`, the pack folders in `folders`, a made set and
//! the next pack in `made`, the desktop's entry in `entry`.

use nkb_adapters::i18n;
use nkb_app::advance_sequence::{Ports, RouteRequest, Sent};
use nkb_app::ports::{Clearing, SettingChange};
use nkb_app::{AdvanceSequence, Message, SettingsMessage};
use nkb_core::hotkeys::{Bindings, HotkeyAction, HotkeyChord};

use super::command::{Command, MainNews, Told};
use super::folders::{PackOpening, open_pack};
use super::folds::Collapse;
use super::hold::Hold;
use super::memory::Memory;
use super::view::{Legend, ValueBand, View, shown, view_between};
use crate::focus::Standing;

/// What carrying out one command came to: what the palette draws now and
/// what an open window is told. All of it may be nothing.
#[derive(Default)]
pub(super) struct Carried {
    pub(super) view: Option<View>,
    pub(super) told: Option<Told>,
    /// The compact state to draw after a click on the collapse button, and a
    /// line when saving it failed for a reason not said before - what
    /// [`Collapse::toggle`] answers, handed on as the shortcut hands it on.
    pub(super) toggled: Option<(bool, Option<String>)>,
}

impl Carried {
    /// The palette drawn anew, and nothing told.
    pub(super) fn drawn(view: View) -> Self {
        Self {
            view: Some(view),
            ..Self::default()
        }
    }

    /// A window told, and the palette left as it stands.
    pub(super) fn told(told: Told) -> Self {
        Self {
            told: Some(told),
            ..Self::default()
        }
    }
}

/// Everything a command changes, owned by this thread.
///
/// The ports come in as references, so a test builds one with a registrar
/// that answers what the test dictates and a store that keeps every save.
pub(super) struct Worker<'a> {
    pub(super) sequence: AdvanceSequence,
    /// The pack the messages are about - the one opened, or the last one
    /// tried. It changes when the tester chooses another one that opens.
    pub(super) pack: String,
    pub(super) memory: &'a Memory<'a>,
    pub(super) hold: Hold<'a>,
    pub(super) ports: &'a Ports<'a>,
    pub(super) standing: &'a Standing,
    /// The default table of this system - what a restore gives back.
    pub(super) defaults: Bindings,
    /// Which character a `Ctrl+Alt` chord types as `AltGr` (`D88`).
    pub(super) types: &'a dyn Fn(HotkeyChord) -> Option<char>,
    /// How the palette was asked to deliver, until the first time the
    /// shortcuts are held. Only then: a sentence telling the tester to paste
    /// each value would promise a flow that a palette with no shortcuts does
    /// not have (`D71`).
    pub(super) route: Option<RouteRequest>,
    /// Whether the palette is compact. Here, beside the commands, because two
    /// ways reach it - the shortcut, taken in front of the sequence, and the
    /// button in the pack band, which arrives as a command (`UX-GUI-004`) -
    /// and one switch is what keeps them from disagreeing.
    pub(super) collapse: Collapse<'a>,
    /// The value that went out last, as the palette shows it. Kept to say it
    /// again when the windows speak another language (`D224`).
    pub(super) last_sent: Option<Sent>,
}

impl Worker<'_> {
    /// Carries out what the main thread asked for.
    pub(super) fn carry_out(&mut self, command: Command) -> Carried {
        match command {
            Command::ChooseValue { pack, value } => self.choose_value(&pack, &value),
            Command::CopyShown(shown) => self.copy_shown(&shown),
            Command::Pause => self.pause(),
            // Held already. Taking them again would say every line about them
            // twice. Where a
            // desktop holds them nothing was given back, so there is nothing to
            // take, and asking it again would put its window in front of the
            // person a second time.
            Command::Resume if self.hold.live().is_some() || self.hold.on_the_desktop() => {
                Carried::default()
            }
            Command::Resume => Carried::drawn(self.resume()),
            // The arrows beside the next value (`D120`): through the sequence,
            // as the shortcuts go, so a click and a press cannot walk the pack
            // two ways. Nothing is sent, so the value band keeps what it shows.
            Command::Skip => self.step(HotkeyAction::SkipValue),
            Command::Back => self.step(HotkeyAction::BackOneValue),
            Command::Pack(direction) => self.step_pack(direction),
            Command::NotSent(why) => self.not_sent(why),
            // Here, on the thread that holds the pack and the clipboard: the
            // value is built from the pack in memory (`W5`), and on Linux the
            // process that set the clipboard is the one serving it.
            Command::Copy(key, button) => self.copy(&key, button),
            Command::CopyReport => self.copy_report(),
            Command::UseClipboard => self.use_clipboard(),
            Command::TurnOffClipboard => {
                let said = self.sequence.leave_clipboard(self.ports);
                self.saying(&said)
            }
            // The window's state, not the sequence's: nothing is redrawn but
            // the bands the state shows, and the message band keeps what it
            // says - as after the shortcut.
            Command::ToggleCompact => Carried {
                toggled: Some(self.collapse.toggle()),
                ..Carried::default()
            },
            Command::ShortcutList(open) => self.remember_list(open),
            Command::TeamFolder(chosen) => self.team_folder(chosen),
            Command::Language(chosen) => self.speak(chosen),
            Command::Look(change) => self.keep_look(change),
            Command::Assistants(allowed) => self.allow_assistants(allowed),
            Command::UseMade { rule, start } => self.use_made(rule, start.as_deref()),
            Command::SetClearing(clearing) => self.clear_this_way(clearing),
            Command::WelcomeDone => self.welcome_done(),
            Command::EnableEntry => {
                let news = self.hold.make_entry();
                self.entry_news(news, true)
            }
            Command::RemoveEntry => {
                let news = self.hold.remove_entry();
                self.entry_news(news, false)
            }
            Command::Shortcuts => self.tell_shortcuts(),
            Command::Shortcut { action, chord } => self.change_shortcut(action, chord),
            Command::DefaultShortcuts => self.default_shortcuts(),
        }
    }

    /// A step through the pack without typing, and what the palette says of it.
    fn step(&mut self, action: HotkeyAction) -> Carried {
        let outcome = self.sequence.on_action(action, self.ports);
        self.saying(&outcome.messages)
    }

    /// Clipboard mode from the tester's click (`D99`), between presses like
    /// every command, so the route never changes under a value in flight. It
    /// is the request `--clipboard` makes at start, with the same warning that
    /// the clipboard is replaced.
    ///
    /// 🔴 And under the same rule as that request (`D71`): while nothing
    /// drives the palette, a sentence telling the tester to paste each value
    /// would promise a flow there is none of. So the click waits where
    /// `--clipboard` waits, and `take` keeps it the moment the shortcuts are
    /// held. Paused is not that: the window that paused them gives them back
    /// when it closes.
    fn use_clipboard(&mut self) -> Carried {
        if self.hold.live().is_none() && !self.hold.paused() {
            self.route = Some(RouteRequest::Clipboard);
            return Carried::default();
        }
        let said = self
            .sequence
            .choose_route(RouteRequest::Clipboard, self.ports);
        self.saying(&said)
    }

    /// `D101`: the way asked for, in effect from the next press and kept for
    /// the next run. Between presses like every command, so a value in flight
    /// keeps the way it started with. The band is rebuilt as the route switch
    /// rebuilds it, with the line about saving when the save failed for a
    /// reason not said before. Asked for the way in effect already, it changes
    /// nothing and saves nothing.
    fn clear_this_way(&mut self, clearing: Clearing) -> Carried {
        if clearing == self.sequence.clearing() {
            return Carried::default();
        }
        self.sequence.set_clearing(clearing);
        let lines = self
            .memory
            .keep(SettingChange::Clearing(clearing))
            .into_iter()
            .collect();
        Carried::drawn(self.view(lines, ValueBand::Keep, None))
    }

    /// Testing starts at the first value (`D109`), with nothing sent yet
    /// (`D214`): what went into the box to try it is neither where the real
    /// field starts nor what the report block is about. The palette shows it as
    /// it appears, so the view is drawn. A save that failed for a reason not
    /// said before is said, like every other change.
    fn welcome_done(&mut self) -> Carried {
        let moved = self.sequence.start_over();
        let lines: Vec<String> = self
            .memory
            .keep(SettingChange::WelcomeDone)
            .into_iter()
            .collect();
        let band = if moved {
            self.last_sent = None;
            ValueBand::Clear
        } else {
            ValueBand::Keep
        };
        Carried {
            view: (moved || !lines.is_empty()).then(|| self.view(lines, band, None)),
            ..Carried::default()
        }
    }

    /// Opens `asked` in place of the pack in use, and the view that says what
    /// came of it.
    ///
    /// `None` when `asked` is the pack in use: choosing it again must not send
    /// `7 / 34` back to the start.
    ///
    /// The value sent last stays on screen, whatever its pack: a ticket is
    /// often written after moving on (`UX-GUI-106`). A pack that cannot be
    /// opened changes nothing - `choose_pack` leaves the pack in use and its
    /// place as they were - and says why, naming the pack that was asked for.
    pub(super) fn choose(&mut self, asked: &str) -> Option<View> {
        match open_pack(&mut self.sequence, self.memory, &mut self.pack, asked) {
            PackOpening::Same => None,
            PackOpening::New(said) => Some(self.view(said, ValueBand::Keep, None)),
            PackOpening::Failed(said) => Some(self.failed(said)),
        }
    }

    /// Opens `asked` when it is another pack, then makes `value` the one the
    /// next press sends - the main window (UX2). The view says what came of
    /// it, and so does an answer for that window when nothing did.
    ///
    /// A pack that cannot be opened stops here, and says why, exactly as a
    /// pack row does. A value the pack in use does not hold changes nothing and
    /// is said: the window offered it from its own reading of the catalogue,
    /// and the palette sends from the pack it holds (`W5`).
    fn choose_value(&mut self, asked: &str, value: &str) -> Carried {
        let mut said = match open_pack(&mut self.sequence, self.memory, &mut self.pack, asked) {
            PackOpening::Same => Vec::new(),
            PackOpening::New(said) => said,
            PackOpening::Failed(said) => return self.not_chosen(said),
        };
        if !self.sequence.choose_next(value) {
            said.push(i18n::value_gone(value, &shown(&self.sequence, &self.pack)));
            return self.not_chosen(said);
        }
        Carried::drawn(self.view(said, ValueBand::Keep, None))
    }

    /// Nothing came of a choice in the main window. It says why, and so does the
    /// palette: the window may have closed as it asked.
    fn not_chosen(&self, said: Vec<String>) -> Carried {
        Carried {
            told: Some(Told::Main(MainNews::NotChosen(said.clone()))),
            ..Carried::drawn(self.failed(said))
        }
    }

    /// The view that says why nothing came of what the tester asked for - a
    /// minimized palette comes back to say it (`UX-GUI-101`).
    pub(super) fn failed(&self, said: Vec<String>) -> View {
        self.view(said, ValueBand::Keep, None).comes_back()
    }

    /// The table the settings give now, and what cannot be used of them.
    pub(super) fn in_effect(&self) -> (Bindings, Vec<SettingsMessage>) {
        self.memory
            .kept
            .borrow()
            .bindings(self.defaults, self.types)
    }

    /// A view of the palette as it stands, saying what the sequence said.
    pub(super) fn saying(&self, said: &[Message]) -> Carried {
        let bindings = self.memory.bindings.get();
        let lines = said
            .iter()
            .map(|message| i18n::message(message, &bindings))
            .collect();
        Carried::drawn(self.view(lines, ValueBand::Keep, None))
    }

    /// A view made between presses, carrying the sentence about the pause
    /// while it lasts.
    pub(super) fn view(
        &self,
        messages: Vec<String>,
        value: ValueBand,
        legend: Option<Legend>,
    ) -> View {
        View {
            legend,
            ..view_between(
                &self.sequence,
                &self.pack,
                messages,
                value,
                self.standing,
                self.hold.held_back(),
            )
        }
    }
}

#[cfg(test)]
mod tests;
