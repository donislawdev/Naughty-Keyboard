//! What a window's callbacks hold: a weak handle to the value the window
//! belongs to.
//!
//! The window is a field of that value, so a callback holding the value itself
//! would keep the two alive for each other and neither would ever go away. Each
//! callback therefore holds it weakly, and once the value is gone it does
//! nothing. Every window on the main thread needs this for each of its
//! callbacks, and for a look it takes again in a moment, so the rule is here
//! once and a window's wiring says only what each callback does.

use std::rc::Rc;

use nkb_adapters::query::KeyPress;
use slint::{CloseRequestResponse, SharedString};

/// A callback, or a look taken again later, that hands `act` the owner.
pub(crate) fn on<T: 'static>(owner: &Rc<T>, act: impl Fn(&Rc<T>) + 'static) -> impl Fn() + 'static {
    let act = on_value(owner, move |owner, ()| act(owner));
    move || act(())
}

/// [`on`] for a callback that brings something with it - the row clicked, the
/// unit chosen.
pub(crate) fn on_value<T: 'static, A>(
    owner: &Rc<T>,
    act: impl Fn(&Rc<T>, A) + 'static,
) -> impl Fn(A) + 'static {
    let owner = Rc::downgrade(owner);
    move |value| {
        if let Some(owner) = owner.upgrade() {
            act(&owner, value);
        }
    }
}

/// A key press, answered with whether the window took it. Shift is left out:
/// what it did to the key is in the text already.
pub(crate) fn on_press<T: 'static>(
    owner: &Rc<T>,
    press: impl Fn(&Rc<T>, KeyPress<'_>) -> bool + 'static,
) -> impl Fn(SharedString, bool, bool, bool, bool) -> bool + 'static {
    let owner = Rc::downgrade(owner);
    move |text, control, alt, _shift, meta| {
        owner.upgrade().is_some_and(|owner| {
            press(
                &owner,
                KeyPress {
                    text: text.as_str(),
                    control,
                    alt,
                    meta,
                },
            )
        })
    }
}

/// [`on_press`] for a press in one line of a form, which comes with the number
/// of the line.
pub(crate) fn on_line_press<T: 'static>(
    owner: &Rc<T>,
    press: impl Fn(&Rc<T>, usize, KeyPress<'_>) -> bool + 'static,
) -> impl Fn(i32, SharedString, bool, bool, bool, bool) -> bool + 'static {
    let owner = Rc::downgrade(owner);
    move |line, text, control, alt, _shift, meta| {
        let (Some(owner), Ok(line)) = (owner.upgrade(), usize::try_from(line)) else {
            return false;
        };
        press(
            &owner,
            line,
            KeyPress {
                text: text.as_str(),
                control,
                alt,
                meta,
            },
        )
    }
}

/// The Close button of the window's own frame. `close` hides the window itself,
/// after the keyboard went back to where it was, so the toolkit is told to
/// leave the window as it is.
pub(crate) fn on_frame_close<T: 'static>(
    owner: &Rc<T>,
    close: impl Fn(&Rc<T>) + 'static,
) -> impl Fn() -> CloseRequestResponse + 'static {
    let close = on(owner, close);
    move || {
        close();
        CloseRequestResponse::KeepWindowShown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Owner(RefCell<Vec<String>>);

    impl Owner {
        fn note(&self, what: &str) {
            self.0.borrow_mut().push(what.to_owned());
        }
    }

    /// Each kind of callback reaches the owner while it lives, keeps nothing
    /// alive, and is silent afterwards.
    #[test]
    fn a_callback_reaches_its_owner_and_never_keeps_it_alive() {
        let owner = Rc::new(Owner::default());
        let plain = on(&owner, |owner| owner.note("plain"));
        let value = on_value(&owner, |owner, row: i32| owner.note(&row.to_string()));
        let press = on_press(&owner, |owner, press| {
            owner.note(press.text);
            assert!(press.control && !press.alt && press.meta);
            true
        });
        let frame = on_frame_close(&owner, |owner| owner.note("closed"));
        assert_eq!(Rc::strong_count(&owner), 1, "nothing holds the owner");

        plain();
        value(7);
        assert!(press("k".into(), true, false, true, true));
        assert_eq!(frame(), CloseRequestResponse::KeepWindowShown);
        assert_eq!(*owner.0.borrow(), ["plain", "7", "k", "closed"]);

        drop(owner);
        plain();
        value(7);
        assert!(
            !press("k".into(), true, false, true, true),
            "nobody took it"
        );
        assert_eq!(frame(), CloseRequestResponse::KeepWindowShown);
    }
}
