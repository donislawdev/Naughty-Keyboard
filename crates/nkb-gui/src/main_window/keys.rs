//! What a key means in the main window, before the search is offered it.

use nkb_adapters::page::Step;
use nkb_adapters::query::KeyPress;
use slint::platform::Key;

use crate::look::Page;

/// What a key press asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Asks {
    /// Clear the search, or close the window when there is none.
    Escape,
    /// Do the main thing with what is chosen.
    Enter,
    /// Move to another line.
    Step(Step),
    /// Back to the search, whatever has the keyboard.
    Search,
    /// To another page of the window.
    Turn(Page),
    /// The help on the page that is shown.
    Help,
    /// The bar at the left edge with icons alone, or with their names again.
    Collapse,
    /// Nothing of the window's own - a letter for the search, or a key the
    /// toolkit uses.
    Other,
}

/// What `press` asks for.
///
/// Compared with the toolkit's own names for the keys rather than with
/// characters written here, so a key the toolkit renames does not go quiet.
pub(super) fn asked(press: KeyPress<'_>) -> Asks {
    let mut letters = press.text.chars();
    let (Some(key), None) = (letters.next(), letters.next()) else {
        return Asks::Other;
    };
    if press.control || press.alt || press.meta {
        // Ctrl+F, and on macOS the Command key, which the toolkit reports as
        // Control. Pressed with Alt it is a letter of some keyboards.
        if !press.control || press.alt || press.meta {
            return Asks::Other;
        }
        // The pages by the order they stand in at the left edge.
        return match key {
            'f' | 'F' => Asks::Search,
            'b' | 'B' => Asks::Collapse,
            '1' => Asks::Turn(Page::Values),
            '2' => Asks::Turn(Page::Generators),
            '3' => Asks::Turn(Page::Tools),
            '4' => Asks::Turn(Page::Help),
            '5' => Asks::Turn(Page::Settings),
            _ => Asks::Other,
        };
    }
    let is = |named: Key| key == char::from(named);
    if is(Key::Escape) {
        return Asks::Escape;
    }
    if is(Key::Return) {
        return Asks::Enter;
    }
    if is(Key::F1) {
        return Asks::Help;
    }
    [
        (Key::UpArrow, Step::Up),
        (Key::DownArrow, Step::Down),
        (Key::PageUp, Step::PageUp),
        (Key::PageDown, Step::PageDown),
        (Key::Home, Step::First),
        (Key::End, Step::Last),
        (Key::RightArrow, Step::In),
        (Key::LeftArrow, Step::Out),
    ]
    .into_iter()
    .find(|(named, _)| is(*named))
    .map_or(Asks::Other, |(_, step)| Asks::Step(step))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pressed(text: &str, control: bool, alt: bool) -> Asks {
        asked(KeyPress {
            text,
            control,
            alt,
            meta: false,
        })
    }

    #[test]
    fn a_key_asks_for_what_it_is_for_and_a_letter_for_nothing() {
        let named = |key: Key| pressed(&char::from(key).to_string(), false, false);
        assert_eq!(named(Key::Escape), Asks::Escape);
        assert_eq!(named(Key::Return), Asks::Enter);
        assert_eq!(named(Key::F1), Asks::Help);
        assert_eq!(named(Key::F2), Asks::Other);
        assert_eq!(named(Key::DownArrow), Asks::Step(Step::Down));
        assert_eq!(named(Key::LeftArrow), Asks::Step(Step::Out));
        assert_eq!(named(Key::Tab), Asks::Other, "the toolkit's own");
        assert_eq!(pressed("f", false, false), Asks::Other);
        assert_eq!(pressed("", false, false), Asks::Other);
        assert_eq!(pressed("ab", false, false), Asks::Other);
    }

    /// `AltGr` comes as Control and Alt together, and types a letter.
    #[test]
    fn only_control_and_f_goes_back_to_the_search() {
        assert_eq!(pressed("f", true, false), Asks::Search);
        assert_eq!(pressed("F", true, false), Asks::Search);
        assert_eq!(pressed("f", true, true), Asks::Other);
        assert_eq!(pressed("g", true, false), Asks::Other);
        assert_eq!(pressed("2", true, false), Asks::Turn(Page::Generators));
        assert_eq!(pressed("2", true, true), Asks::Other);
        let down = char::from(Key::DownArrow).to_string();
        assert_eq!(pressed(&down, false, true), Asks::Other);
    }
}
