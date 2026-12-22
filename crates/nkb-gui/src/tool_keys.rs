//! What a key press means in the Tools window (`D207`), by the names the
//! toolkit gives the keys. What a box holds and what the window shows of it
//! are `nkb_adapters::tool_text`'s and `nkb_adapters::tool_view`'s, which the
//! browser extension shares.

use nkb_adapters::query::{KeyPress, is_shortcut, is_typed_text};

/// Which way the list moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scroll {
    Up,
    Down,
    PageUp,
    PageDown,
    Top,
    Bottom,
}

/// What a key press means in the Tools window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Meaning<'a> {
    /// Text to add at the end of the box.
    Type(&'a str),
    /// Backspace: the last thing the box holds goes.
    EraseLast,
    /// The paste key: the clipboard's text goes at the end of the box.
    Paste,
    /// Esc: the window closes.
    Close,
    NextTool,
    PreviousTool,
    /// Tab: the keyboard goes to the other box, where there is one.
    OtherBox,
    Scroll(Scroll),
    /// Not the window's: the press travels on.
    NotOurs,
}

/// What a key press means. The paste key is the system's - `Ctrl+V`, and
/// `Cmd+V` on a Mac, which the toolkit reports as control - with nothing
/// else held. Enter types a line feed, U+000A: a box holds lines too.
#[must_use]
pub fn meaning(press: KeyPress<'_>) -> Meaning<'_> {
    use slint::platform::Key as Named;
    let is = |key: Named| press.text == slint::SharedString::from(key).as_str();
    let tool_key = press.control || press.meta;
    if is(Named::Escape) {
        Meaning::Close
    } else if is(Named::Tab) || is(Named::Backtab) {
        match (tool_key, is(Named::Tab)) {
            (true, true) => Meaning::NextTool,
            (true, false) => Meaning::PreviousTool,
            (false, _) => Meaning::OtherBox,
        }
    } else if is(Named::Backspace) {
        Meaning::EraseLast
    } else if is(Named::Return) {
        Meaning::Type("\n")
    } else if let Some(scroll) = scroll_of(&is) {
        Meaning::Scroll(scroll)
    } else if press.control && !press.alt && !press.meta && press.text.eq_ignore_ascii_case("v") {
        Meaning::Paste
    } else if is_shortcut(press) || !is_typed_text(press.text) {
        Meaning::NotOurs
    } else {
        Meaning::Type(press.text)
    }
}

fn scroll_of(is: &impl Fn(slint::platform::Key) -> bool) -> Option<Scroll> {
    use slint::platform::Key as Named;
    [
        (Named::UpArrow, Scroll::Up),
        (Named::DownArrow, Scroll::Down),
        (Named::PageUp, Scroll::PageUp),
        (Named::PageDown, Scroll::PageDown),
        (Named::Home, Scroll::Top),
        (Named::End, Scroll::Bottom),
    ]
    .into_iter()
    .find_map(|(key, scroll)| is(key).then_some(scroll))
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

    fn named(key_name: slint::platform::Key) -> String {
        slint::SharedString::from(key_name).to_string()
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
    fn the_window_keys_mean_what_the_footer_says() {
        let tab = named(slint::platform::Key::Tab);
        let backtab = named(slint::platform::Key::Backtab);
        fn with(text: &str, control: bool, meta: bool) -> Meaning<'_> {
            meaning(KeyPress {
                text,
                control,
                alt: false,
                meta,
            })
        }
        assert_eq!(with(&tab, false, false), Meaning::OtherBox);
        assert_eq!(with(&backtab, false, false), Meaning::OtherBox);
        assert_eq!(with(&tab, true, false), Meaning::NextTool);
        assert_eq!(
            with(&tab, false, true),
            Meaning::NextTool,
            "Control on a Mac"
        );
        assert_eq!(with(&backtab, true, false), Meaning::PreviousTool);
        let escape = named(slint::platform::Key::Escape);
        assert_eq!(with(&escape, false, false), Meaning::Close);
        let backspace = named(slint::platform::Key::Backspace);
        assert_eq!(with(&backspace, false, false), Meaning::EraseLast);
        let enter = named(slint::platform::Key::Return);
        assert_eq!(with(&enter, false, false), Meaning::Type("\n"));
        let keys = [
            (slint::platform::Key::UpArrow, Scroll::Up),
            (slint::platform::Key::DownArrow, Scroll::Down),
            (slint::platform::Key::PageUp, Scroll::PageUp),
            (slint::platform::Key::PageDown, Scroll::PageDown),
            (slint::platform::Key::Home, Scroll::Top),
            (slint::platform::Key::End, Scroll::Bottom),
        ];
        for (name, scroll) in keys {
            assert_eq!(with(&named(name), false, false), Meaning::Scroll(scroll));
        }
        let delete = named(slint::platform::Key::Delete);
        assert_eq!(with(&delete, false, false), Meaning::NotOurs);
    }
}
