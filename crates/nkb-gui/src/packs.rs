//! The pack window on the main thread: opened on request, filled from
//! [`PackPicker`], closed with the keyboard handed back.
//!
//! # The one moment the tool takes the keyboard
//!
//! `ux-spec.md` 5.2: the pack search is the only moment the tool holds the
//! keyboard focus, and on closing the focus goes back to the field it was taken
//! from - or the tool says it could not. The palette refuses the focus for the
//! whole run (`D62`), so this is a window of its own.
//!
//! 🔴 Showing the window does not give it the keyboard, and that is measured
//! rather than read: `tools/sonda-okno-paczek`, 2026-09-29, the shortcut sent
//! from a third process. Shown alone the window stayed behind the application
//! under test 3 times out of 3 and the letters meant for the search went into
//! the field under test. Asking for the foreground on this thread after the
//! shortcut worked 3 out of 3, and handing it back BEFORE hiding put the next
//! letter in the field again 3 out of 3. So opening asks and reads back, and
//! closing hands back and then hides - in that order.
//!
//! # What runs where
//!
//! All of it on the MAIN thread, like `focus` - but the reading of the packs,
//! which `packs/reading.rs` does on a helper thread, so that a team folder on
//! a share that answers slowly does not freeze the window and the palette with
//! it. The worker asks for the window through the palette's `open-packs`
//! callback and learns the choice through [`Command`]. The pack in use comes
//! the other way, through [`InUse`].
//!
//! # What is decided here, and what is not
//!
//! Which packs match, which row is selected and what Enter comes to are
//! [`PackPicker`]'s. This module moves its answers onto the window and acts on
//! them - and nothing in it needs a screen to be tested: the keyboard is a
//! trait, the worker a channel, the palette's message band a closure.
//!
//! # Leaving it for another window
//!
//! A tester who clicks another window, or switches away, has put the keyboard
//! there. The window closes and does NOT hand the keyboard back - handing it
//! back would take it from where the tester just put it (`OBS-147`). Before
//! this it stayed on top without the keyboard, and once, after a real
//! shortcut, without a word either (`OBS-149`). Slint reports the change as the
//! query line losing focus for `window-activation`, the only reason the view
//! passes on. Minimizing the window is leaving it too - and why it then hides
//! a moment later rather than at once, and comes back on the screen and not
//! in the taskbar, is `on_request`'s (`OBS-183`). So is why the report alone
//! is not taken for leaving: on X11 the window opened by its shortcut got it
//! as the shortcut was let go, and closed with the keyboard still in it
//! (`OBS-268`).
//!
//! # Coming in while the shortcut is still held
//!
//! 🔴 The window can get the keyboard of its own thread before it gets the
//! foreground: `show()` activates it there, and winit then reports every key
//! held at that moment as pressed - the shortcut's Alt and Shift. The tester
//! lets go while the application under test is still in front, so the
//! releases go there, and Slint keeps believing the keys held. It forgets
//! modifiers when a window goes inactive, never when one becomes active, and
//! it keeps them for the whole process. Once the foreground arrives, every
//! letter of the search came with Alt and the query line took it for a
//! shortcut - the tester typed and nothing happened, without a word
//! (`OBS-151`, `slint.md` 2.34, read in winit 0.30.13 and i-slint-core
//! 1.18.1). So the window forgets them itself when it becomes active: see
//! [`forget_held_modifiers`].
//!
//! # Opening at the size it was designed for
//!
//! 🔴 The window is created long before it is first shown - by the backend, as
//! the event loop starts - and at that moment it had not built its element tree
//! yet. Its layout then answered with a maximum width no larger than its
//! content's minimum, and the window opened 360 wide instead of 440 every time
//! (`OBS-154`). So the constructor builds the tree before the loop starts: see
//! `build_before_the_loop`.

mod reading;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::Instant;

use nkb_adapters::LentFocus;
use nkb_adapters::generator_form::Opening;
use nkb_adapters::i18n::{self, Environment, FoldersLabel, PacksLabel, Startup};
use nkb_app::Ended;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::callbacks::{on, on_frame_close, on_press, on_value};
use crate::focus::{HANDLE_WAIT, POLL, window_handle};
use crate::live::{Command, InUse};
use crate::on_request;
use crate::pack_folders::{FolderLink, SharedFolders};
use crate::value_window::HandedOver;
use crate::{HintRow, PacksWindow, PickRow};
use nkb_adapters::picker::{Chosen, Folding, PackPicker, Row, RowKind};
use nkb_adapters::query::{KeyPress, Pressed};

pub use reading::LIST_WAIT;
use reading::{Reader, Shown};

/// Moving the keyboard to the pack window and back.
///
/// A trait so what the window does with the answers is tested without a
/// system that has windows to move between. The errors are the system layer's
/// own words, because they go into a sentence as its reason.
pub trait Keyboard {
    /// Remembers who holds the keyboard - before the window shows, because
    /// afterwards the answer is the window itself.
    fn remember(&self);
    /// Takes the keyboard for `window`, the raw handle of the pack window.
    ///
    /// # Errors
    ///
    /// Why it stayed elsewhere.
    fn take(&self, window: Option<u64>) -> Result<(), String>;
    /// Gives it back to whoever was remembered.
    ///
    /// # Errors
    ///
    /// Why it could not be given back.
    fn give_back(&self, window: Option<u64>) -> Result<(), String>;
    /// Hands over who was remembered, to another window that takes the keyboard
    /// from this one (`value_window.rs`). Nothing is remembered here
    /// afterwards.
    fn pass_on(&self) -> Option<LentFocus> {
        None
    }
    /// Remembers who another window remembered, instead of who holds the
    /// keyboard now - which is that other window.
    fn take_over(&self, lent: LentFocus) {
        let _ = lent;
        self.remember();
    }
}

/// The system's keyboard, through [`LentFocus`].
#[derive(Debug, Default)]
pub struct SystemKeyboard {
    lent: Cell<Option<LentFocus>>,
}

impl Keyboard for SystemKeyboard {
    fn remember(&self) {
        self.lent.set(Some(LentFocus::remember()));
    }

    fn take(&self, window: Option<u64>) -> Result<(), String> {
        self.lent
            .get()
            .unwrap_or_else(LentFocus::remember)
            .take_for(window)
            .map_err(|error| error.to_string())
    }

    fn give_back(&self, window: Option<u64>) -> Result<(), String> {
        // Nothing remembered means nothing was lent: the window never opened.
        self.lent.take().map_or(Ok(()), |lent| {
            lent.give_back(window).map_err(|error| error.to_string())
        })
    }

    fn pass_on(&self) -> Option<LentFocus> {
        self.lent.take()
    }

    fn take_over(&self, lent: LentFocus) {
        self.lent.set(Some(lent));
    }
}

/// The pack window and what it shows while it is open.
pub struct Packs {
    window: PacksWindow,
    /// `Some` while the window is open. Read fresh on every opening, so the
    /// list says what is on disk now and the query starts empty.
    shown: RefCell<Option<Shown>>,
    /// How the packs are read for an opening (`packs/reading.rs`).
    reader: Reader,
    keyboard: Box<dyn Keyboard>,
    commands: Sender<Command>,
    in_use: InUse,
    /// Puts a line in the palette's message band - where every other sentence
    /// about the tool goes, and where the tester looks after the window closes.
    say: Box<dyn Fn(String)>,
    /// Where the team's and the tester's own packs are (`D173`): read again on
    /// every opening, so a pack file fixed on disk shows at the next one. Shared
    /// with the pack folders window, which changes the team folder (`D175`).
    folders: SharedFolders,
    /// Opens the pack folders window - set once it exists - and the cell this
    /// window hands the keyboard it lent over in.
    open_folders: RefCell<Option<Box<dyn Fn()>>>,
    handed_over: HandedOver,
    /// Opens the generator window - set once it exists - with the generator of
    /// the row chosen and the rule that row says (`D178`, `D217`).
    open_generator: RefCell<Option<OpenGenerator>>,
}

/// What opens the generator window: handed what it opens with.
pub type OpenGenerator = Box<dyn Fn(Opening)>;

impl Packs {
    /// The window, labelled and wired, not yet shown.
    #[must_use]
    pub fn new(
        window: PacksWindow,
        keyboard: Box<dyn Keyboard>,
        commands: Sender<Command>,
        in_use: InUse,
        say: Box<dyn Fn(String)>,
        link: FolderLink,
    ) -> Rc<Self> {
        label(&window);
        // After the words, which are part of what the layout measures.
        build_before_the_loop(window.window());
        let packs = Rc::new(Self {
            window,
            shown: RefCell::new(None),
            reader: Reader::default(),
            keyboard,
            commands,
            in_use,
            say,
            folders: link.folders,
            open_folders: RefCell::new(None),
            handed_over: link.handed_over,
            open_generator: RefCell::new(None),
        });
        wire(&packs);
        packs
    }

    /// Whether the window is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.shown.borrow().is_some()
    }

    /// Opens the window on the pack in use, or brings it back to the front.
    ///
    /// Asked again while open - the shortcut, or a click on the pack's name in
    /// the palette, with the window already up - it keeps the list, the query
    /// and the window it will hand the keyboard back to, brings the window
    /// back should it stand minimized, and asks for the keyboard again. A
    /// tester who clicked away finds it closed instead (the module header,
    /// "Leaving it for another window").
    pub fn open(self: &Rc<Self>) {
        if !self.is_open() {
            self.keyboard.remember();
            self.read();
        }
        // On every opening, the first and the next ones alike: a window that
        // never got the keyboard can be minimized while it stays open.
        if let Err(error) = on_request::bring_up(self.window.window()) {
            *self.shown.borrow_mut() = None;
            (self.say)(i18n::startup_failure(
                Startup::WindowFailed,
                &error.to_string(),
            ));
            return;
        }
        self.window.invoke_focus_search();
        self.take_keyboard(Instant::now());
    }

    /// Hands the keyboard back, then hides the window.
    ///
    /// 🔴 In THAT order: while the window is in front the tool may move the
    /// foreground, and once it is hidden the system has already given it to
    /// somebody - measured, see the module header.
    ///
    /// A window already closed hands nothing back - nothing was lent - and is
    /// hidden all the same: one still standing would be a window that answers
    /// no key and that its own close button does not close (`OBS-183`).
    pub fn close(&self) {
        if self.is_open()
            && let Err(reason) = self.keyboard.give_back(window_handle(self.window.window()))
        {
            (self.say)(i18n::environment(Environment::FocusNotReturned, &reason));
        }
        let _ = self.window.hide();
        *self.shown.borrow_mut() = None;
    }

    /// What opens the pack folders window from this one's button and row.
    pub fn set_open_folders(&self, open: Box<dyn Fn()>) {
        *self.open_folders.borrow_mut() = Some(open);
    }

    /// The button and the row of the pack folders window: ask for it, and stay
    /// up until it has taken the keyboard, as [`Self::to_generator`] does.
    fn to_folders(&self) {
        let Some(open) = self.open_folders.borrow_mut().take() else {
            return;
        };
        open();
        *self.open_folders.borrow_mut() = Some(open);
    }

    /// What opens the generator window from this one's first rows.
    pub fn set_open_generator(&self, open: OpenGenerator) {
        *self.open_generator.borrow_mut() = Some(open);
    }

    /// The row of a generator: asks for its window, and stays up,
    /// holding the keyboard, until that one has taken it - see
    /// [`Self::hand_keyboard_over`] and [`Self::give_way`].
    fn to_generator(&self, opening: Opening) {
        let Some(open) = self.open_generator.borrow_mut().take() else {
            return;
        };
        open(opening);
        *self.open_generator.borrow_mut() = Some(open);
    }

    /// Hands the keyboard this window lent over to the window it opened - the
    /// generators' or the pack folders' - which calls this just before it
    /// shows: closing that one gives the keyboard back to the field under test.
    /// This window stays up.
    ///
    /// Before that window shows, because showing it makes this one inactive,
    /// and an inactive window closes (`left`). A window the tester left while
    /// the other one was made has nothing to hand over, and that one
    /// remembers who holds the keyboard instead.
    pub fn hand_keyboard_over(&self) {
        if self.is_open() {
            self.handed_over.set(self.keyboard.pass_on());
        }
    }

    /// Gives way to the window it opened, which calls this once it has taken
    /// the keyboard, or could not: this window closes without handing anything
    /// back - it handed the keyboard over - and hides.
    ///
    /// 🔴 Not before. Hidden while it held the foreground, it had the system
    /// give the foreground to the application under test until the other
    /// window took it, and the digits typed then went into the field under
    /// test (`OBS-248`, `value_window.rs`). Nor at the Enter
    /// that asked for the other window: that one is made at its first opening,
    /// and the wait is longer still (`OBS-148`).
    pub fn give_way(&self) {
        if !self.is_open() {
            return;
        }
        *self.shown.borrow_mut() = None;
        let _ = self.window.hide();
    }

    /// The window stopped being the active one: the tester is elsewhere.
    ///
    /// Closes without a word and without handing the keyboard back - it is
    /// where the tester put it - and hides once the event is over, for the
    /// reason `on_request` gives. Our own hand-back in [`Packs::close`] makes
    /// the window inactive too, and whenever that report arrives, this finds a
    /// window already closed and hidden, and nothing changes.
    fn left(self: &Rc<Self>) {
        if !on_request::has_left(self.window.window()) {
            return;
        }
        *self.shown.borrow_mut() = None;
        on_request::hide_once_left(
            self,
            |packs| !packs.is_open(),
            |packs| packs.window.window(),
        );
    }

    /// Asks for the keyboard as soon as the window has a handle to ask with.
    ///
    /// The handle comes from the window manager a moment after `show()` - 15
    /// to 17 ms in the probe, 258 to 489 ms for the palette at startup - so this
    /// asks again every [`POLL`] and gives up after [`HANDLE_WAIT`], saying so.
    fn take_keyboard(self: &Rc<Self>, started: Instant) {
        let handle = window_handle(self.window.window());
        if handle.is_none() && started.elapsed() < HANDLE_WAIT {
            slint::Timer::single_shot(
                POLL,
                on(self, move |packs| {
                    if packs.is_open() {
                        packs.take_keyboard(started);
                    }
                }),
            );
            return;
        }
        self.take_with(handle);
    }

    /// Takes the keyboard for `handle`, and says so when the system keeps it
    /// elsewhere - the letters of the search would go to the application under
    /// test, so silence here would be the worst answer.
    ///
    /// What the poll in `open` ends in. Public so a test with no window handle
    /// to wait for can reach the same code.
    pub fn take_with(&self, handle: Option<u64>) {
        if let Err(reason) = self.keyboard.take(handle) {
            (self.say)(i18n::environment(Environment::PacksFocusNotTaken, &reason));
        }
    }

    /// A key press for the query - kept for the list while it is still
    /// being read.
    fn press(&self, press: KeyPress<'_>) -> bool {
        let pressed = match self.shown.borrow_mut().as_mut() {
            Some(Shown::Picking(picker)) => picker.press(press),
            Some(Shown::Reading { query, .. }) => query.press(press),
            None => return false,
        };
        if pressed == Pressed::Changed {
            self.show_list();
        }
        pressed != Pressed::NotOurs
    }

    fn move_selection(&self, step: fn(&mut PackPicker)) {
        if self.with_picker(step).is_some() {
            self.show_selected();
        }
    }

    fn click(&self, row: i32) {
        let Ok(row) = usize::try_from(row) else {
            return;
        };
        let Some(chosen) = self.with_picker(|picker| picker.click(row)) else {
            return;
        };
        self.show_selected();
        self.act(chosen);
    }

    /// A click on the fold mark of row `row`.
    fn toggle(&self, row: i32) {
        let Ok(row) = usize::try_from(row) else {
            return;
        };
        self.folded(|picker| picker.toggle(row));
    }

    /// Shows what a fold key or a click on a fold mark did: the rows again
    /// when they changed, the selection alone when only it moved - so the
    /// list keeps its place whenever it can.
    fn folded(&self, fold: impl FnOnce(&mut PackPicker) -> Folding) {
        match self.with_picker(fold) {
            Some(Folding::Reshaped) => self.show_list(),
            Some(Folding::Moved) => self.show_selected(),
            Some(Folding::Nothing) | None => {}
        }
    }

    /// What Enter or a click comes to.
    fn act(&self, chosen: Chosen) {
        match chosen {
            // Nothing can be chosen - nothing matches, or nothing loads. The
            // window stays, because closing it would look like a choice.
            Chosen::Nothing => {}
            // A fold opened or closed - the window stays, with its new rows.
            Chosen::Folded => self.show_list(),
            Chosen::InUse => self.close(),
            Chosen::Pack(pack) => self.hand_over(Command::Choose(pack)),
            Chosen::Value { pack, value } => self.hand_over(Command::ChooseValue { pack, value }),
            Chosen::Restart { pack, value } => self.hand_over(Command::Restart { pack, value }),
            Chosen::Generator(opening) => self.to_generator(opening),
            Chosen::OwnPacks => self.to_folders(),
        }
    }

    /// Hands a choice to the worker and closes.
    fn hand_over(&self, command: Command) {
        // The worker is gone only when the shortcuts died, and the palette said
        // so then. Said again, so the choice is not lost without a word.
        if self.commands.send(command).is_err()
            && let Some(line) = i18n::ended(Ended::ShortcutsGone)
        {
            (self.say)(line);
        }
        self.close();
    }

    /// Acts on the list - `None` while there is none: the window is closed,
    /// or its packs are still being read.
    fn with_picker<T>(&self, act: impl FnOnce(&mut PackPicker) -> T) -> Option<T> {
        match self.shown.borrow_mut().as_mut() {
            Some(Shown::Picking(picker)) => Some(act(picker)),
            Some(Shown::Reading { .. }) | None => None,
        }
    }

    /// The query, the rows and everything that follows them - or, while the
    /// packs are being read, the query and the sentence that says so.
    fn show_list(&self) {
        let shown = self.shown.borrow();
        let picker = match shown.as_ref() {
            Some(Shown::Picking(picker)) => picker,
            Some(Shown::Reading { query, .. }) => {
                self.window.set_query(query.as_str().into());
                self.window
                    .set_rows(ModelRc::new(VecModel::from(Vec::<PickRow>::new())));
                self.window.set_selected(-1);
                self.window.set_summary(SharedString::new());
                self.window
                    .set_empty_text(i18n::packs_label(PacksLabel::Reading).into());
                return;
            }
            None => return,
        };
        self.window.set_query(picker.query().into());
        self.window.set_rows(ModelRc::new(VecModel::from(
            picker.rows().iter().map(pick_row).collect::<Vec<_>>(),
        )));
        self.window.set_selected(selected(picker));
        self.window.set_summary(picker.summary().into());
        self.window.set_empty_text(picker.empty_text().into());
    }

    /// The selection alone - the rows stay as they are, and so does the
    /// list's scroll position.
    fn show_selected(&self) {
        if let Some(Shown::Picking(picker)) = self.shown.borrow().as_ref() {
            self.window.set_selected(selected(picker));
        }
    }

    /// The window, for a test that reads what it shows.
    #[must_use]
    pub fn window(&self) -> &PacksWindow {
        &self.window
    }
}

impl on_request::InTheWay for Packs {
    /// Open means holding the keyboard: the window closes when the tester
    /// leaves it (the module header, "Leaving it for another window").
    fn at_a_send(&self) -> on_request::AtASend {
        if self.is_open() {
            on_request::AtASend::Holds
        } else {
            on_request::AtASend::Closed
        }
    }
    fn close(&self) {
        Self::close(self);
    }
}

/// Every modifier key Slint keeps a pressed state for - `InternalKeyboardModifierState`
/// in i-slint-core 1.18.1, read, not guessed. A key missing here would stay
/// stuck, so the list is all of them rather than the shortcut's own.
pub(crate) const MODIFIERS: [slint::platform::Key; 8] = [
    slint::platform::Key::Alt,
    slint::platform::Key::AltGr,
    slint::platform::Key::Control,
    slint::platform::Key::ControlR,
    slint::platform::Key::Shift,
    slint::platform::Key::ShiftR,
    slint::platform::Key::Meta,
    slint::platform::Key::MetaR,
];

/// Tells `window` that no modifier is held - on the moment the window becomes
/// active, see the module header.
///
/// Releases, not a reset: Slint has no public way to clear its modifier state,
/// and a release of each key is the one event that clears it. A key still
/// physically held at that moment is forgotten too, and the cost is named: a
/// letter typed while the tester keeps holding the shortcut's Alt goes into
/// the query instead of being passed on as `Alt+letter`. The pack window has
/// no such shortcut, and the tool's own shortcuts are taken by the system
/// before any window sees them. The reverse error - every letter lost - is
/// what `OBS-151` measured.
///
/// Public so the probe `tools/sonda-klawisze` (`akord naprawa`) runs this very
/// code on a live window.
pub fn forget_held_modifiers(window: &slint::Window) {
    for key in MODIFIERS {
        window.dispatch_event(slint::platform::WindowEvent::KeyReleased { text: key.into() });
    }
}

/// Makes `window` build its whole element tree now, so that the size the
/// backend creates it with is the size its layout asks for.
///
/// 🔴 Measured, not read (`OBS-154`, `slint.md` 2.40, Slint 1.18.1, winit
/// backend). The backend creates every window, hidden, as the event loop
/// starts, at the preferred size of its layout, and a later `show()` keeps that
/// size. A window that was never shown, drawn or sent an event has not built
/// its whole tree, and its layout then reports a maximum no larger than its
/// content's minimum: the pack window was created 360 x 560 instead of
/// 440 x 560. Once the tree is built the same window asks for 440 x 560, with
/// no maximum, and is created at that size.
///
/// A pointer leaving the window is the lightest event Slint answers by building
/// the tree first (`process_mouse_input`), and on a window nothing hovers over
/// it does nothing else. Slint has no public call that only builds the tree.
/// Should a later Slint build it before answering for the layout, this becomes
/// a no-op, and `tests/packs_size.rs` says so.
pub(crate) fn build_before_the_loop(window: &slint::Window) {
    window.dispatch_event(slint::platform::WindowEvent::PointerExited);
}

/// The callbacks of the window.
fn wire(packs: &Rc<Packs>) {
    let window = &packs.window;
    window.on_open_folders(on(packs, |packs| packs.to_folders()));
    window.on_query_pressed(on_press(packs, |packs, press| packs.press(press)));
    window.on_next(on(packs, |packs| packs.move_selection(PackPicker::next)));
    window.on_previous(on(packs, |packs| {
        packs.move_selection(PackPicker::previous)
    }));
    window.on_choose(on(packs, |packs| {
        let chosen = packs.with_picker(PackPicker::enter);
        packs.act(chosen.unwrap_or(Chosen::Nothing));
    }));
    window.on_toggled(on_value(packs, |packs, row| packs.toggle(row)));
    window.on_fold(on(packs, |packs| packs.folded(PackPicker::fold)));
    window.on_unfold(on(packs, |packs| packs.folded(PackPicker::unfold)));
    window.on_clicked(on_value(packs, |packs, row| packs.click(row)));
    window.on_cancel(on(packs, |packs| packs.close()));
    window.on_deactivated(on(packs, Packs::left));
    window.on_activated(on(packs, |packs| {
        forget_held_modifiers(packs.window.window());
    }));
    window
        .window()
        .on_close_requested(on_frame_close(packs, |packs| packs.close()));
}

/// Every word that does not change while the window is open.
fn label(window: &PacksWindow) {
    window.set_window_title(i18n::packs_label(PacksLabel::Title).into());
    window.set_heading(i18n::packs_label(PacksLabel::Heading).into());
    window.set_search_label(i18n::packs_label(PacksLabel::Search).into());
    window.set_current_label(i18n::packs_label(PacksLabel::InUse).into());
    window.set_folders_link(i18n::folders_label(FoldersLabel::Link).into());
    window.set_folders_link_action(i18n::folders_label(FoldersLabel::LinkAction).into());
    let hints: Vec<HintRow> = [
        (PacksLabel::KeyEnter, PacksLabel::UseSelected),
        (PacksLabel::KeyEscape, PacksLabel::Close),
        (PacksLabel::KeyArrows, PacksLabel::Move),
        (PacksLabel::KeyFold, PacksLabel::Fold),
    ]
    .into_iter()
    .map(|(key, action)| HintRow {
        key: i18n::packs_label(key).into(),
        action: i18n::packs_label(action).into(),
    })
    .collect();
    window.set_hints(ModelRc::new(VecModel::from(hints)));
}

/// One row as the window draws it. The only place a [`Row`] becomes a
/// [`PickRow`], so the two cannot drift apart in two conversions.
fn pick_row(row: &Row) -> PickRow {
    PickRow {
        title: row.title.as_str().into(),
        detail: row.detail.as_str().into(),
        badge: row
            .badge
            .as_ref()
            .map_or_else(SharedString::new, |badge| badge.text.as_str().into()),
        has_badge: row.badge.is_some(),
        badge_risky: row.badge.as_ref().is_some_and(|badge| badge.risky),
        badge_current: row.badge.as_ref().is_some_and(|badge| badge.current),
        current: row.current,
        enabled: row.enabled,
        // A pack and a value are a name over a detail line, with no key
        // combination. A heading - the fold of the values used last too - is
        // one line of its own look. The restart row is one line with its
        // shortcut at the end - the shape of a row in the shortcuts window, so
        // it reads as an action and not as a value.
        single_line: matches!(
            row.kind,
            RowKind::Heading | RowKind::Fold | RowKind::Restart
        ),
        heading: matches!(row.kind, RowKind::Heading | RowKind::Fold),
        key: row
            .key
            .as_deref()
            .map_or_else(SharedString::new, SharedString::from),
        has_key: row.key.is_some(),
        tree: row.tree,
        child: row.child,
        foldable: row.fold.is_some(),
        open: row.fold == Some(true),
        // What a pack is for is read whole (point 6). What a value types is
        // a preview, in the typeface of values (point 5).
        detail_wraps: matches!(row.kind, RowKind::Pack | RowKind::OwnPacks),
        adds: row.kind == RowKind::OwnPacks,
        detail_mono: row.kind == RowKind::Value,
        aside: row
            .aside
            .as_deref()
            .map_or_else(SharedString::new, SharedString::from),
        has_aside: row.aside.is_some(),
    }
}

/// The selected row for the view, or `-1` - which no row's index equals - when
/// nothing can be selected.
fn selected(picker: &PackPicker) -> i32 {
    picker
        .selected()
        .and_then(|at| i32::try_from(at).ok())
        .unwrap_or(-1)
}

fn strings(lines: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        lines
            .iter()
            .map(|line| SharedString::from(line.as_str()))
            .collect::<Vec<_>>(),
    ))
}
