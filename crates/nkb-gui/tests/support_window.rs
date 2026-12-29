//! The window that asks for support (`D234`), with no screen: what its buttons do,
//! and that it says why the page did not open.
//!
//! When it comes, and that it comes once, is tested where the count is kept
//! (`nkb-core`, `support.rs` and `nkb-app`, `keep_settings.rs`). That it leaves the
//! keyboard where it was needs a desktop and is measured on one.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod offscreen;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nkb_adapters::KeptFocus;
use nkb_adapters::theme::theme_named;
use nkb_gui::dress::Look;
use nkb_gui::look::SupportWindow;
use nkb_gui::support::{Request, Wiring};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, Weak};

/// What a click on Donate is answered with, and how often it was asked.
struct Browser {
    answer: RefCell<Result<(), String>>,
    asked: Cell<u32>,
}

fn opened(browser: &Rc<Browser>) -> (Rc<Request>, SupportWindow) {
    let browser = Rc::clone(browser);
    let request = Request::new(Wiring {
        palette: Weak::default(),
        look: Look::usual(*theme_named("dark").expect("a theme of the table")),
        own_frame: false,
        kept: KeptFocus::remember(),
        donate: Box::new(move || {
            browser.asked.set(browser.asked.get() + 1);
            browser.answer.borrow().clone()
        }),
    });
    request.open();
    let window = request.window().expect("the window is open");
    assert!(window.window().is_visible());
    (request, window)
}

fn browser(answer: Result<(), String>) -> Rc<Browser> {
    Rc::new(Browser {
        answer: RefCell::new(answer),
        asked: Cell::new(0),
    })
}

fn is_closed(request: &Request, window: &SupportWindow) -> bool {
    request.window().is_none() && !window.window().is_visible()
}

#[test]
fn donate_opens_the_page_and_closes_the_window() {
    let _surface = offscreen::start(480, 400);
    let browser = browser(Ok(()));
    let (request, window) = opened(&browser);
    window.invoke_donate();
    assert_eq!(browser.asked.get(), 1);
    assert!(is_closed(&request, &window));
}

#[test]
fn a_page_that_did_not_open_is_named_and_the_window_stays() {
    let surface = offscreen::start(480, 400);
    let browser = browser(Err(String::from("The page did not open: example")));
    let (request, window) = opened(&browser);
    let before = window.get_wanted_height();
    window.invoke_donate();
    assert_eq!(window.get_failed(), "The page did not open: example");
    assert!(!is_closed(&request, &window));
    // The strip is made as the window is drawn, and the window grows by it.
    let _ = offscreen::draw(&surface, 480, 400);
    assert!(
        window.get_wanted_height() > before,
        "the window has no room for the sentence"
    );
    window.invoke_done();
    assert!(is_closed(&request, &window));
}

#[test]
fn the_button_of_the_frame_closes_it_and_asks_nothing() {
    let _surface = offscreen::start(480, 400);
    let browser = browser(Ok(()));
    let (request, window) = opened(&browser);
    window.window().dispatch_event(WindowEvent::CloseRequested);
    assert!(is_closed(&request, &window));
    assert_eq!(browser.asked.get(), 0);
    // The small window closing asks for it too, and there is nothing left.
    request.close();
}
