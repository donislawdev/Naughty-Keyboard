//! A shortcut as the two scenes of this directory take it on the command line: an
//! id and a chord, `1=Alt+Shift+N`. Lives in a subdirectory with no `main.rs`, so
//! that Cargo does not take it for an example.

use nkb_sys::hotkey::{Hotkey, HotkeyId};

/// The code a key of the vocabulary is written in: letters and digits are their ASCII
/// codes, `F1` to `F24` run from `0x70`, and Space is `0x20`.
fn vk_of(key: &str) -> Option<u16> {
    let upper = key.to_ascii_uppercase();
    if upper == "SPACE" {
        return Some(0x20);
    }
    if let Some(number) = upper.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        return (1..=24).contains(&number).then(|| 0x70 + number - 1);
    }
    let mut chars = upper.chars();
    match (chars.next(), chars.next()) {
        (Some(letter), None) if letter.is_ascii_alphanumeric() => Some(letter as u16),
        _ => None,
    }
}

/// The shortcut `spec` names, or nothing when it names none.
pub fn parse(spec: &str) -> Option<Hotkey> {
    let (id, chord) = spec.split_once('=')?;
    let mut hotkey = Hotkey {
        id: HotkeyId(id.parse().ok()?),
        ctrl: false,
        alt: false,
        shift: false,
        win: false,
        vk: 0,
    };
    for part in chord.split('+') {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" => hotkey.ctrl = true,
            "alt" => hotkey.alt = true,
            "shift" => hotkey.shift = true,
            "win" | "super" => hotkey.win = true,
            _ => hotkey.vk = vk_of(part)?,
        }
    }
    (hotkey.vk != 0).then_some(hotkey)
}
