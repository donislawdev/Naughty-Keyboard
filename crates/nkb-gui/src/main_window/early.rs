//! The keyboard from the shortcut to the moment the main window is there.
//!
//! The window is made when it is asked for, and that takes a while: measured
//! 2026-12-29 in a release build, 53 to 59 ms from the shortcut to the keyboard
//! in the window. On Windows a program may take the foreground only while the
//! last key was its own, and the shortcut stops being that with the next letter
//! a person types. So somebody who did not wait for the window got one without
//! the keyboard, and everything they typed went into the field under test - 8
//! times out of 8, in debug and in release (`tools/okno-paczek.ps1`, scene
//! `pospiech`).
//!
//! The small window is there already. It takes the keyboard at the shortcut
//! itself, keeps the letters, and hands both on: the program that has the
//! foreground may give it to another window of its own whenever it likes.
//!
//! Windows alone. On macOS the whole program is brought to the front, and on
//! Linux a window manager is asked, so neither counts keys like this - and the
//! small window has its one filter of events taken there (`room`, `focus`).

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle as _;
use slint::winit_030::winit::event::{ElementState, WindowEvent};
use slint::winit_030::{EventResult, WinitWindowAccessor as _};

use crate::Palette;
use crate::focus::window_handle;
use crate::keyboard::Keyboard;
use crate::on_request::small_window;

/// The keyboard in the small window, for a main window still being made.
pub(super) struct Early {
    small: Palette,
    typed: Rc<RefCell<Vec<String>>>,
}

impl Early {
    /// Takes the keyboard now. `None` where there is no need, no small window
    /// to take it, or the system refused - and the main window then asks for
    /// itself, once it is there.
    pub(super) fn take(keyboard: &dyn Keyboard) -> Option<Self> {
        if !cfg!(windows) {
            return None;
        }
        let small = small_window()?;
        let handle = window_handle(small.window())?;
        keyboard.take(Some(handle)).ok()?;
        let typed: Rc<RefCell<Vec<String>>> = Rc::default();
        small.window().on_winit_window_event({
            let typed = Rc::clone(&typed);
            move |_, event| match event {
                WindowEvent::KeyboardInput {
                    event,
                    is_synthetic,
                    ..
                } => {
                    // A synthetic press is a key held since before: the shortcut's.
                    if event.state == ElementState::Pressed
                        && !is_synthetic
                        && let Some(text) = event.text.as_deref().and_then(kept)
                    {
                        typed.borrow_mut().push(text);
                    }
                    EventResult::PreventDefault
                }
                _ => EventResult::Propagate,
            }
        });
        Some(Self { small, typed })
    }

    /// The window that has the keyboard meanwhile.
    pub(super) fn handle(&self) -> Option<u64> {
        window_handle(self.small.window())
    }

    /// What was typed so far, in order, as the toolkit names the keys.
    pub(super) fn typed(&self) -> Vec<String> {
        self.typed.take()
    }
}

impl Drop for Early {
    fn drop(&mut self) {
        self.small
            .window()
            .on_winit_window_event(|_, _| EventResult::Propagate);
    }
}

/// A key as the toolkit names it, when it is one a search can use: a letter,
/// Enter, Backspace or Escape. A chord of Control comes as another control
/// character, and there is no page yet for it to work on.
fn kept(text: &str) -> Option<String> {
    match text {
        // The system's Enter is a carriage return, the toolkit's a line feed.
        "\r" => Some(String::from("\n")),
        "\u{8}" | "\u{1b}" => Some(text.to_owned()),
        _ if text.chars().any(char::is_control) => None,
        _ => Some(text.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use slint::SharedString;
    use slint::platform::Key;

    use super::kept;

    /// Named by the toolkit, because the window compares with its names.
    #[test]
    fn the_keys_of_a_search_are_kept_under_the_names_of_the_toolkit() {
        let toolkit = |key: Key| Some(SharedString::from(key).to_string());
        assert_eq!(kept("\r"), toolkit(Key::Return));
        assert_eq!(kept("\u{8}"), toolkit(Key::Backspace));
        assert_eq!(kept("\u{1b}"), toolkit(Key::Escape));
        for letter in ["a", " ", "\u{142}", "\u{1F600}"] {
            assert_eq!(kept(letter), Some(letter.to_owned()));
        }
        // Control+F, Tab and a Delete that some layouts give as text.
        for other in ["\u{6}", "\t", "\u{7f}"] {
            assert_eq!(kept(other), None, "{other:?}");
        }
    }
}
