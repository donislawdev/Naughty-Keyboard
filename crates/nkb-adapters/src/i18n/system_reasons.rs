//! Why the system did not do what a window asked of it, as the end of the
//! sentence that says so (`ux-spec.md` 6 B, `D224`).
//!
//! `nkb-sys` gives these reasons as types with an English `Display`, for the
//! command line and for a log. A sentence of a window in another language would
//! end in English with it, so the windows take the words from here instead.

use nkb_sys::spaces::SpacesError;
use nkb_sys::window::{FocusError, KeyMenuError, StackingError};

use super::fill::fill;
use crate::language::said;

fn pattern_focus_reason(error: &FocusError) -> &'static str {
    said!(match error {
        FocusError::Unsupported { .. } => {
            "this version cannot move the keyboard between windows on {system} yet"
        }
        FocusError::StyleRefused => {
            "the system did not keep the setting that stops a click on the palette from taking the keyboard"
        }
        FocusError::StillForeground => {
            "a window of Naughty Keyboard is still in front, so the next shortcut would type into it"
        }
        FocusError::NotTaken => {
            "the system kept another window in front, so what you type now goes to that window"
        }
        FocusError::HandleUnavailable => "the window was not ready in time",
        FocusError::StillMinimized => "the system kept the window minimized",
    })
}

/// Why the keyboard did not go where it was asked to.
#[must_use]
pub fn focus_reason(error: &FocusError) -> String {
    let system = match error {
        FocusError::Unsupported { system } => system,
        _ => "",
    };
    fill(pattern_focus_reason(error), &[("system", system)])
}

fn pattern_menu_reason(error: &KeyMenuError) -> &'static str {
    said!(match error {
        KeyMenuError::Unsupported { .. } => {
            "this version cannot keep the menu of a window shut on {system} yet"
        }
        KeyMenuError::Refused => {
            "the system did not allow it, so Alt+Space opens the menu, and the menu takes the next key"
        }
        KeyMenuError::HandleUnavailable => {
            "the window was not ready in time, so Alt+Space may open the menu"
        }
    })
}

/// Why the menu of the shortcuts window could not be kept shut.
#[must_use]
pub fn menu_reason(error: &KeyMenuError) -> String {
    let system = match error {
        KeyMenuError::Unsupported { system } => system,
        _ => "",
    };
    fill(pattern_menu_reason(error), &[("system", system)])
}

fn pattern_spaces_reason(error: &SpacesError) -> &'static str {
    said!(match error {
        SpacesError::NotMainThread => "the program asked from the wrong place in its own code",
        SpacesError::NoApplication => "the system did not name the program its windows belong to",
        SpacesError::NoWindow => "the program has no window yet",
        SpacesError::NotKept { .. } => {
            "the system kept the old setting on {failed} of {windows} windows"
        }
    })
}

/// Why the palette was not let into the space of an application in full screen.
#[must_use]
pub fn spaces_reason(error: &SpacesError) -> String {
    let (failed, windows) = match error {
        SpacesError::NotKept { failed, windows } => (failed.to_string(), windows.to_string()),
        _ => (String::new(), String::new()),
    };
    fill(
        pattern_spaces_reason(error),
        &[("failed", &failed), ("windows", &windows)],
    )
}

fn pattern_stacking_reason(error: &StackingError) -> &'static str {
    said!(match error {
        StackingError::HandleUnavailable => "the window was not ready in time",
        StackingError::NotAside => "the system kept the palette on top",
        StackingError::NotBack => "the system did not put the palette back on top",
    })
}

/// Why the palette did not leave the top of the other windows, or go back there.
#[must_use]
pub fn stacking_reason(error: &StackingError) -> &'static str {
    pattern_stacking_reason(error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reason_ends_a_sentence_and_holds_no_empty_slot() {
        let said = [
            focus_reason(&FocusError::Unsupported { system: "Wayland" }),
            focus_reason(&FocusError::StyleRefused),
            focus_reason(&FocusError::StillForeground),
            focus_reason(&FocusError::NotTaken),
            focus_reason(&FocusError::HandleUnavailable),
            focus_reason(&FocusError::StillMinimized),
            menu_reason(&KeyMenuError::Unsupported { system: "Wayland" }),
            menu_reason(&KeyMenuError::Refused),
            menu_reason(&KeyMenuError::HandleUnavailable),
            spaces_reason(&SpacesError::NotMainThread),
            spaces_reason(&SpacesError::NoApplication),
            spaces_reason(&SpacesError::NoWindow),
            spaces_reason(&SpacesError::NotKept {
                failed: 1,
                windows: 3,
            }),
            stacking_reason(&StackingError::HandleUnavailable).to_owned(),
            stacking_reason(&StackingError::NotAside).to_owned(),
            stacking_reason(&StackingError::NotBack).to_owned(),
        ];
        for line in &said {
            assert!(!line.contains(['{', '}']), "{line}");
            assert!(!line.is_empty() && !line.ends_with('.'), "{line}");
            assert!(line.starts_with(char::is_lowercase), "{line}");
        }
        assert!(said[0].contains("Wayland"), "{}", said[0]);
        assert!(said[6].contains("Wayland"), "{}", said[6]);
        assert!(said[12].contains("1 of 3"), "{}", said[12]);
    }
}
