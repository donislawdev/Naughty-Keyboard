//! What a key press means in a box of a tool, by the names the toolkit gives
//! the keys. What a box does not want travels on to the window (`main_window`'s
//! own `keys`): Escape, the arrows, the pages, the search.

use nkb_adapters::query::{KeyPress, is_shortcut, is_typed_text};
use slint::SharedString;
use slint::platform::Key;

/// What a key press means in a box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Meaning<'a> {
    /// Text to add at the end of the box.
    Type(&'a str),
    /// Backspace: the last thing the box holds goes.
    EraseLast,
    /// The paste key: the clipboard's text goes at the end of the box.
    Paste,
    NextTool,
    PreviousTool,
    /// Tab: the keyboard goes to the box after this one, where there is one.
    NextBox,
    /// Not the box's: the press travels on.
    NotOurs,
}

/// What a key press means. The paste key is the system's - `Ctrl+V`, and
/// `Cmd+V` on a Mac, which the toolkit reports as control - with nothing
/// else held. Enter types a line feed, U+000A: a box holds lines too.
pub(super) fn meaning(press: KeyPress<'_>) -> Meaning<'_> {
    let is = |key: Key| press.text == SharedString::from(key).as_str();
    let tool_key = press.control || press.meta;
    if is(Key::Tab) || is(Key::Backtab) {
        match (tool_key, is(Key::Tab)) {
            (true, true) => Meaning::NextTool,
            (true, false) => Meaning::PreviousTool,
            (false, true) => Meaning::NextBox,
            (false, false) => Meaning::NotOurs,
        }
    } else if is(Key::Backspace) {
        Meaning::EraseLast
    } else if is(Key::Return) {
        Meaning::Type("\n")
    } else if press.control && !press.alt && !press.meta && press.text.eq_ignore_ascii_case("v") {
        Meaning::Paste
    } else if is_shortcut(press) || !is_typed_text(press.text) {
        Meaning::NotOurs
    } else {
        Meaning::Type(press.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> KeyPress<'_> {
        KeyPress {
            text,
            control: false,
            alt: false,
            meta: false,
        }
    }

    #[test]
    fn letters_type_and_the_paste_key_pastes_on_every_system() {
        assert_eq!(meaning(key("a")), Meaning::Type("a"));
        assert_eq!(meaning(key("\u{105}")), Meaning::Type("\u{105}"));
        for letter in ["v", "V"] {
            let press = KeyPress {
                control: true,
                ..key(letter)
            };
            assert_eq!(meaning(press), Meaning::Paste, "{letter}");
        }
        // Ctrl on a Mac is meta to the toolkit, and Ctrl+Alt+V is AltGr's.
        let mac_ctrl = KeyPress {
            meta: true,
            ..key("v")
        };
        let both = KeyPress {
            control: true,
            alt: true,
            ..key("v")
        };
        assert_eq!(meaning(mac_ctrl), Meaning::NotOurs);
        assert_ne!(meaning(both), Meaning::Paste);
        let copy = KeyPress {
            control: true,
            ..key("c")
        };
        assert_eq!(meaning(copy), Meaning::NotOurs, "nothing copies (D85)");
    }

    #[test]
    fn a_key_with_a_name_does_its_own_thing_or_travels_on() {
        let pressed = |name: Key, control: bool, meta: bool| {
            let text = SharedString::from(name).to_string();
            let meant = meaning(KeyPress {
                text: &text,
                control,
                alt: false,
                meta,
            });
            match meant {
                Meaning::Type(text) => format!("types {text:?}"),
                other => format!("{other:?}"),
            }
        };
        assert_eq!(pressed(Key::Tab, false, false), "NextBox");
        assert_eq!(pressed(Key::Backtab, false, false), "NotOurs");
        assert_eq!(pressed(Key::Tab, true, false), "NextTool");
        assert_eq!(
            pressed(Key::Tab, false, true),
            "NextTool",
            "Control on a Mac"
        );
        assert_eq!(pressed(Key::Backtab, true, false), "PreviousTool");
        assert_eq!(pressed(Key::Backspace, false, false), "EraseLast");
        assert_eq!(pressed(Key::Return, false, false), "types \"\\n\"");
        for travels in [
            Key::Escape,
            Key::UpArrow,
            Key::DownArrow,
            Key::LeftArrow,
            Key::RightArrow,
            Key::PageUp,
            Key::PageDown,
            Key::Home,
            Key::End,
            Key::Delete,
            Key::F1,
        ] {
            assert_eq!(pressed(travels, false, false), "NotOurs", "{travels:?}");
        }
    }
}
