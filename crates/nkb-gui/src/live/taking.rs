//! Taking the shortcuts, and naming them once the desktop or the system has answered:
//! the methods of the worker that register the table in effect, say what came of it, and
//! put the words that name the shortcuts on the palette. Giving them back for the
//! shortcuts window belongs here too, as does telling that window what a desktop holds.
//! Kept apart from the loop so that `live.rs` stays under the ceiling of `D113`.

use nkb_adapters::i18n;
use nkb_app::Ended;
use nkb_core::hotkeys::Bindings;

use super::{Carried, Legend, ShortcutsNow, Told, ValueBand, View, Worker, legend_of};

impl Worker<'_> {
    /// The shortcuts window is opening: the shortcuts are given back, and the window is
    /// told the table it edits.
    ///
    /// Where a desktop holds them nothing is given back - see the module - so the palette
    /// is not redrawn and the answer says what the desktop gave instead.
    pub(super) fn pause(&mut self) -> Carried {
        let desktop = self.hold.desktop_now();
        let given_back = desktop.is_none();
        if given_back {
            self.hold.pause();
        }
        Carried {
            view: given_back.then(|| self.view(Vec::new(), ValueBand::Keep, None)),
            told: Some(Told::Paused(ShortcutsNow {
                bindings: self.in_effect().0,
                registered: self.hold.registered.clone(),
                desktop,
            })),
            toggled: None,
        }
    }

    /// What the shortcuts window is told when the desktop's hold changed, and `None`
    /// where no desktop holds the shortcuts.
    pub(super) fn given_news(&self) -> Option<Told> {
        self.hold.desktop_now().map(Told::Given)
    }

    /// The thread behind the shortcuts has ended, and the palette's view of it.
    ///
    /// `ShortcutsGone` always has a sentence, and the window is up: the stop flag
    /// was not set, or the loop would have stopped. Every view says it from now on,
    /// as it says any reason nothing is held, until a resume holds them again.
    pub(super) fn listener_gone(&mut self) -> View {
        let why = i18n::ended(Ended::ShortcutsGone).into_iter().collect();
        self.hold.lose(why);
        self.view(Vec::new(), ValueBand::Keep, None)
    }

    /// Takes the shortcuts the settings give now, and the palette's view of
    /// it - with the words naming them, which may have changed.
    ///
    /// What the file wishes and cannot have is said again: it is still true,
    /// and the tester may just have looked at it in the window.
    pub(super) fn resume(&mut self) -> View {
        self.resume_after(Vec::new())
    }

    /// [`Worker::resume`], with `lines` said before what it has to say.
    pub(super) fn resume_after(&mut self, mut lines: Vec<String>) -> View {
        let (bindings, refused) = self.in_effect();
        lines.extend(
            refused.iter().filter_map(|message| {
                i18n::settings_message(message, &self.memory.file, &bindings)
            }),
        );
        lines.extend(self.take(bindings));
        let legend = self.naming(bindings);
        self.view(lines, ValueBand::Keep, Some(legend))
    }

    /// The words that name the shortcuts, with what the desktop gave where it
    /// chose the chords. The table they follow is the one every sentence of the
    /// palette reads from now on, and it is never saved or registered.
    pub(super) fn naming(&mut self, asked: Bindings) -> Legend {
        let (shown, apart) = self.hold.as_given(asked);
        self.memory.bindings.set(shown);
        Legend {
            links: self.hold.links(),
            ..legend_of(&shown, &apart)
        }
    }

    /// Registers `bindings` in place of whatever is held, and what is worth
    /// saying about it - with the route asked for at start, the first time
    /// the shortcuts are held.
    pub(super) fn take(&mut self, bindings: Bindings) -> Vec<String> {
        let lines = self.hold.take(&bindings);
        self.with_the_route(lines, bindings)
    }

    /// What the palette draws when the desktop has answered the shortcuts it was
    /// asked for: the legend of the table, as after a resume.
    pub(super) fn answered(&mut self, lines: Vec<String>) -> View {
        let asked = self.in_effect().0;
        let legend = self.naming(asked);
        let lines = self.with_the_route(lines, self.memory.bindings.get());
        self.view(lines, ValueBand::Keep, Some(legend))
    }

    /// `lines`, and what the route asked for at start adds once the shortcuts are
    /// held.
    fn with_the_route(&mut self, mut lines: Vec<String>, bindings: Bindings) -> Vec<String> {
        if self.hold.live().is_some()
            && let Some(route) = self.route.take()
        {
            // A system with no direct route starts in clipboard mode here,
            // rather than failing the first press.
            lines.extend(
                self.sequence
                    .choose_route(route, self.ports)
                    .iter()
                    .map(|message| i18n::message(message, &self.pack, &bindings)),
            );
        }
        lines
    }
}
