//! What the two threads say to each other: the commands the main thread sends
//! the worker, and what the worker tells the windows that asked.
//!
//! The types only. What each command does is in `worker`, and how a command
//! waits for the end of a press is in the loop, `live.rs`.

use nkb_adapters::i18n::OwnWindow;
use nkb_app::advance_sequence::ShownValue;
use nkb_app::browse_packs::Direction;
use nkb_app::ports::{Clearing, SettingChange};
use nkb_app::{AdvanceSequence, ValueKey};
use nkb_core::boundary::FieldRule;
use nkb_core::hotkeys::{HotkeyAction, HotkeyChord};

use super::copy::CopyButton;
use super::folders::TeamFolderNews;
use super::settings::SettingsNews;
use super::taking::ShortcutsNews;

/// What the main thread asks the worker to do between presses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Make this value the one the next press sends, opening its pack first
    /// when that is another one - the main window (UX2). By identifiers: the
    /// value is looked up in the pack the worker holds. Answered with
    /// [`MainNews::NotChosen`] when nothing came of it.
    ChooseValue { pack: String, value: String },
    /// Put the value the main window shows on the clipboard, whichever pack it
    /// is in - its Copy button. The value itself and not its identifiers: the
    /// pack need not be in use, and what is copied is what was read. Answered
    /// with [`MainNews::Copied`].
    CopyShown(Box<ShownValue>),
    /// Give the program's shortcuts back to the system - a new one is waited
    /// for, and a press must reach the window rather than send a value (`D235`).
    /// Answered with [`ShortcutsNews::GivenBack`].
    Pause,
    /// Take the shortcuts again, as the settings now give them. The table is
    /// computed here, never carried (`D90`).
    Resume,
    /// Say which shortcuts there are and how each fared. Answered with
    /// [`ShortcutsNews::Stand`].
    Shortcuts,
    /// Give `action` this chord, or its default back for `None`. Answered with
    /// [`ShortcutsNews::Changed`].
    Shortcut {
        action: HotkeyAction,
        chord: Option<HotkeyChord>,
    },
    /// Give every action its default back. Answered with
    /// [`ShortcutsNews::Defaults`].
    DefaultShortcuts,
    /// Put this value on the clipboard for the tester to paste - a Copy button
    /// (`UX-GUI-003`, `D98`). By identifiers, looked up in the pack the worker
    /// holds, so the value copied is the one drawn where the tester clicked -
    /// and which button it was, which says "Copied" when it went (`D121`).
    Copy(ValueKey, CopyButton),
    /// Put the report block of the value sent last on the clipboard - the
    /// block's Copy (`D121`), the action the report shortcut is.
    CopyReport,
    /// Turn clipboard mode on - the route switch under the hint bar
    /// (`UX-GUI-010`, `D99`).
    UseClipboard,
    /// Turn clipboard mode off - the same switch, or the button on the
    /// standing clipboard bar.
    TurnOffClipboard,
    /// Collapse the palette, or expand it - the button at the end of the pack
    /// band (`UX-GUI-004`). What `ToggleVisibility` does, through the same
    /// switch, so a click and a press cannot disagree about the state.
    ToggleCompact,
    /// Remember whether the list of shortcuts at the foot of the palette
    /// stands open - the state the window already drew after a click on its
    /// heading (`D123`). Only remembered here, see
    /// [`super::wire_shortcut_list`].
    ShortcutList(bool),
    /// Type values this way from the next press: the line cleared first, or
    /// the value at the cursor - the clearing switch under the hint bar
    /// (`UX-GUI-005`, `D101`). The way itself rather than "the other one",
    /// which the button before the switch sent: two quick clicks on one half
    /// of a switch that has not redrawn yet then ask twice for the same way,
    /// where two toggles would have undone each other.
    SetClearing(Clearing),
    /// Move the next value one forward without typing - the arrow beside it
    /// (`D120`). What `SkipValue` does, through the same sequence.
    Skip,
    /// Move it one back without typing - the other arrow.
    Back,
    /// Open the pack one step along the main window's list, from its first
    /// value - `NextPack` and `PreviousPack` (`D120`), taken in front of the
    /// sequence and carried out here, where the pack in use and the settings
    /// that remember it live.
    Pack(Direction),
    /// A press that types a value sent nothing, because a window of the
    /// palette's own held the keyboard and could not be closed first
    /// (`OBS-269`): the palette says why. Made by the worker itself, as
    /// `Pack` is, and carried out between presses.
    NotSent(OwnWindow),
    /// The tester closed the welcome window - remember it, so it does not open
    /// again (`[welcome] done`, UX7, `D103`, `D105`), and start the pack over
    /// from its first value (`D109`). Here, because the worker owns the
    /// settings and the sequence for the run.
    WelcomeDone,
    /// Make the entry the desktop wants before it gives the program shortcuts, and
    /// ask it for them again - the link "Enable global shortcuts" (`D145` point 68).
    /// Carried out only while the desktop has said it does not know the program.
    EnableEntry,
    /// Take that entry away again - the link beside it, carried out only for an
    /// entry this program made.
    RemoveEntry,
    /// Make this folder the team folder, or stop using one for `None` - the
    /// page of the folders (`D175`). Answered with [`Told::TeamFolder`].
    TeamFolder(Option<std::path::PathBuf>),
    /// Speak the language with this code in every window, or the one of the
    /// system for `None` - the settings (`D225`). Answered with
    /// [`Told::Settings`].
    Language(Option<String>),
    /// Remember a theme or a size, which the windows have already - the settings.
    /// Answered with [`Told::Settings`].
    Look(SettingChange),
    /// Let AI assistants use the catalogue through `nkb mcp`, or no longer
    /// (`D226`) - the same page. Answered with [`Told::Settings`].
    Assistants(bool),
    /// Walk the values made for this rule in place of the pack in use, from
    /// `start` or from the first - the generators (`D178`). Nothing of
    /// it is remembered: `made` says why.
    UseMade {
        rule: FieldRule,
        start: Option<String>,
    },
}

/// What the worker tells a window other than the palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// Something about the shortcuts - for the page that shows them.
    Shortcuts(ShortcutsNews),
    /// What came of one [`Command::TeamFolder`] - for the page of the
    /// folders.
    TeamFolder(TeamFolderNews),
    /// What came of one [`Command::Language`], [`Command::Look`] or
    /// [`Command::Assistants`] - for the settings. After the view the language is
    /// drawn in.
    Settings(SettingsNews),
    /// A value has just been typed - for the welcome window, which names it
    /// when it was its own box that took it (`UX-GUI-104`). In the words the
    /// palette shows them in: the name, and what the value breaks, empty where
    /// the pack does not say.
    Typed { name: String, breaks: String },
    /// Something the main window shows has changed.
    Main(MainNews),
}

/// What the worker tells the main window. Nobody hears it while the window is
/// closed: it reads everything afresh as it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MainNews {
    /// The pack in use, the next value or the ones used lately may be others
    /// now - to be read from the shared slot (`InUse`).
    InUse,
    /// The value asked for did not become the next one, and why.
    NotChosen(Vec<String>),
    /// What came of a copy, and whether the value is on the clipboard.
    Copied { said: String, done: bool },
}

/// How a window other than the palette hears what the worker has to tell it.
pub type Tell = Box<dyn Fn(Told) + Send>;

/// The palette's own actions: about windows rather than the pack in use, so
/// `PaletteShortcuts` takes them before the sequence sees them.
///
/// `OpenPacks` opens the main window (step 7, K3.2c) through the palette's
/// `open-packs` callback, and `ToggleVisibility` collapses or expands the
/// palette (`D83`). `NextPack` and `PreviousPack` open another pack the way
/// the main window does (`D120`), so the settings remember it - a choice of
/// the palette's, not a step of the sequence.
pub(super) const PALETTE_OWN: [HotkeyAction; 4] = [
    HotkeyAction::OpenPacks,
    HotkeyAction::ToggleVisibility,
    HotkeyAction::NextPack,
    HotkeyAction::PreviousPack,
];

/// Whether a press of `action` does something in this build: the sequence
/// carries it out, or the palette does.
///
/// The hint bar names exactly these (`UX-GUI-007`). Until UX4 it named four
/// chosen ones, and two that work - restarting the pack and collapsing the
/// palette - were found only by reading every shortcut or by accident.
/// The four that do nothing yet stay registered and stay off the bar.
#[must_use]
pub fn wired(action: HotkeyAction) -> bool {
    AdvanceSequence::handles(action) || PALETTE_OWN.contains(&action)
}
