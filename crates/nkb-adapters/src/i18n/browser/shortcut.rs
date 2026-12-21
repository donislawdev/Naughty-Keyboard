//! The sentences of the panel that name a shortcut, as the browser writes it,
//! and the ones about a shortcut that is not set or never reaches the
//! extension.

use nkb_core::hotkeys::HotkeyAction;

use super::{BrowserLabel, pattern_browser_label};
use crate::i18n::palette::pattern_palette_label;
use crate::i18n::{PaletteLabel, action_name, fill};

/// The heading over the value the next press types: `Alt+Shift+N types: value
/// 4 of 12`, with the shortcut as the browser writes it, or `Next to type:
/// value 4 of 12` where none is set.
#[must_use]
pub fn next_heading(index: usize, total: usize, shortcut: Option<&str>) -> String {
    let label = if shortcut.is_some() {
        PaletteLabel::NextValue
    } else {
        PaletteLabel::NextValueUnnamed
    };
    fill(
        pattern_palette_label(label),
        &[
            ("shortcut", shortcut.unwrap_or_default()),
            ("index", &index.to_string()),
            ("total", &total.to_string()),
        ],
    )
}

/// The same heading when the next press only says the pack is finished.
#[must_use]
pub fn next_end_heading(total: usize, shortcut: Option<&str>) -> String {
    let label = if shortcut.is_some() {
        PaletteLabel::NextEndOfPack
    } else {
        PaletteLabel::NextEndOfPackUnnamed
    };
    fill(
        pattern_palette_label(label),
        &[
            ("shortcut", shortcut.unwrap_or_default()),
            ("total", &total.to_string()),
        ],
    )
}

/// Under the next value: `Alt+Shift+P goes back and types value 2`.
#[must_use]
pub fn previous_line(index: usize, shortcut: &str) -> String {
    fill(
        pattern_palette_label(PaletteLabel::PreviousTypes),
        &[("shortcut", shortcut), ("index", &index.to_string())],
    )
}

/// Under the next value: `Alt+Shift+R types value 3 again`.
#[must_use]
pub fn repeat_line(index: usize, shortcut: &str) -> String {
    fill(
        pattern_palette_label(PaletteLabel::RepeatTypes),
        &[("shortcut", shortcut), ("index", &index.to_string())],
    )
}

/// The band of the value that went out, before the first value: names the
/// shortcut that types one, or says to set one - and, where the browser has a
/// shortcut of its own on the program's keys, `browsers_own`, what a press of
/// it does until then.
#[must_use]
pub fn no_value_yet(shortcut: Option<&str>, browsers_own: Option<&str>) -> String {
    if let Some(shortcut) = shortcut {
        return fill(
            pattern_palette_label(PaletteLabel::NoValueYet),
            &[("shortcut", shortcut)],
        );
    }
    let mut said = fill(
        pattern_browser_label(BrowserLabel::NoValueYetUnset),
        &[("action", action_name(HotkeyAction::NextValue))],
    );
    if let Some(own) = browsers_own {
        said.push(' ');
        said.push_str(&fill(
            pattern_browser_label(BrowserLabel::BrowsersOwnUntilSet),
            &[("shortcut", own)],
        ));
    }
    said
}

/// The shortcuts that open a menu of the browser, though the browser lists
/// them as the extension's.
#[must_use]
pub fn menus_taken(shortcuts: &[String]) -> String {
    let label = if shortcuts.len() == 1 {
        BrowserLabel::MenuTakes
    } else {
        BrowserLabel::MenusTake
    };
    fill(
        pattern_browser_label(label),
        &[("shortcuts", &shortcuts.join(", "))],
    )
}
