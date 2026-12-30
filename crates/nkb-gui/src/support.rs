//! The one time the program asks for support (`D234`): a window with two buttons
//! beside the small one, at a start of the program after a lot of use.
//!
//! # Never in the way
//!
//! It comes at the start and not when the last value that was enough is typed,
//! because then a person is working in another application. And it never takes the
//! keyboard, in the same way as the small window (`focus::keep_aside`): somebody
//! who starts the program and types on at once types where they were.
//!
//! # Once
//!
//! That the program has asked is written down before there is a window
//! (`KeptSettings::asks_for_support`). So whatever becomes of the window - closed
//! unread, gone with the program - it does not come again.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use nkb_adapters::KeptFocus;
use nkb_adapters::i18n::{MainLabel, SupportLabel, main_label, support_label};
use nkb_core::screens::Rect;
use slint::{ComponentHandle, LogicalSize, Weak};

use crate::beside::{again, beside_small, framed};
use crate::callbacks::{on, on_frame_close};
use crate::dress::{Look, dress};
use crate::focus::{keep_aside, made_aside, window_handle};
use crate::look::{SupportWindow, SupportWords};
use crate::main_window::SETTLED;
use crate::title_bar::made_for;
use crate::web_pages::{Online, opened};
use crate::{Palette, place};

/// Between two looks at where the small window stands. Two that agree are enough.
const PAUSE: Duration = Duration::from_millis(250);

/// The longest wait for that, after which the window comes all the same.
const LONGEST: Duration = Duration::from_secs(5);

/// What the window is given.
pub struct Wiring {
    /// The small window it stands beside, and waits for.
    pub palette: Weak<Palette>,
    pub look: Look,
    /// The system gives the window no frame (`own_frame`).
    pub own_frame: bool,
    /// Opens the page of Donate, or says why it did not.
    pub donate: Box<dyn Fn() -> Result<(), String>>,
}

/// The window, from the start of the program until a person closes it.
pub struct Request {
    wiring: Wiring,
    window: RefCell<Option<SupportWindow>>,
}

/// Asks, once the small window is there.
pub(crate) fn ask(palette: &Palette, look: Look, own_frame: bool) -> Rc<Request> {
    let request = Request::new(Wiring {
        palette: palette.as_weak(),
        look,
        own_frame,
        donate: Box::new(|| opened(Online::Support)),
    });
    request.open_beside(Instant::now(), None);
    request
}

impl Request {
    #[must_use]
    pub fn new(wiring: Wiring) -> Rc<Self> {
        Rc::new(Self {
            wiring,
            window: RefCell::default(),
        })
    }

    /// Opens once the small window stands still. It is there a moment after it was
    /// shown, then goes to its corner, and then grows by the value it shows.
    fn open_beside(self: &Rc<Self>, began: Instant, last: Option<Rect>) {
        let Some(palette) = self.wiring.palette.upgrade() else {
            return;
        };
        let small = palette.window();
        // Closed meanwhile, and the program is ending.
        if !small.is_visible() {
            return;
        }
        let now = window_handle(small).map(|_| framed(small));
        if (now.is_some() && now == last) || began.elapsed() >= LONGEST {
            self.open();
            return;
        }
        let again = on(self, move |request| request.open_beside(began, now));
        slint::Timer::single_shot(PAUSE, again);
    }

    /// Makes the window and shows it. One that cannot be made is not worth a
    /// sentence: nothing that a person asked for went wrong.
    pub fn open(self: &Rc<Self>) {
        let look = self.wiring.look;
        let made = made_aside(|| made_for(&look.theme, SupportWindow::new));
        let Ok(window) = made else {
            return;
        };
        say(&window);
        dress(&window, look);
        window.set_own_frame(self.wiring.own_frame);
        window.on_donate(on(self, |request| request.donate()));
        window.on_done(on(self, |request| request.close()));
        (window.window()).on_close_requested(on_frame_close(self, |request| request.close()));

        let size = LogicalSize::new(window.get_wanted_width(), window.get_wanted_height());
        let at = beside_small(size, size.width).map(|(at, _)| at);
        if let Some(at) = at {
            window.window().set_position(place::restore(at));
        }
        // Now, and not as the program started: a person has had seconds to go to
        // another window since, the main one of this program included.
        let kept = KeptFocus::remember();
        if window.show().is_err() {
            return;
        }
        again(window.window(), at);
        // The small window came a moment ago, in the same way, and has said it if the
        // keyboard cannot be refused here.
        keep_aside(&window, kept, |_| {});
        #[cfg(target_os = "macos")]
        crate::focus::hand_back_on_press(&window, |_| {});
        self.window.replace(Some(window));
    }

    /// The window, while it is there.
    #[must_use]
    pub fn window(&self) -> Option<SupportWindow> {
        self.window
            .borrow()
            .as_ref()
            .map(SupportWindow::clone_strong)
    }

    /// Opens the page, and closes. When no browser came the window stays, and says
    /// the address.
    fn donate(&self) {
        match (self.wiring.donate)() {
            Ok(()) => self.close(),
            Err(why) => {
                if let Some(window) = self.window() {
                    window.set_failed(why.into());
                }
            }
        }
    }

    pub fn close(&self) {
        let Some(window) = self.window.take() else {
            return;
        };
        let _ = window.hide();
        // Dropped once the event that closed it is over, which may be its own.
        slint::Timer::single_shot(Duration::ZERO, move || {
            drop(window);
            slint::Timer::single_shot(SETTLED, nkb_adapters::give_back_unused);
        });
    }
}

/// Says every word of `window`. It keeps the language it was opened in: it is read
/// once and closed.
pub fn say(window: &SupportWindow) {
    let word = |label| support_label(label).into();
    window.set_words(SupportWords {
        title: word(SupportLabel::Title),
        why: word(SupportLabel::Why),
        counted: word(SupportLabel::Counted),
        donate: main_label(MainLabel::Donate).into(),
        donate_action: main_label(MainLabel::DonateAction).into(),
        close: word(SupportLabel::Close),
    });
}
