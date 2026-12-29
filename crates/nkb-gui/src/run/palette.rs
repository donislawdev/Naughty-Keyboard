//! The palette's window as the main thread prepares it: where it stands, its
//! words before the first view, and the one time it is shown.

use nkb_adapters::i18n::{self, PaletteLabel};
use nkb_adapters::{KeptFocus, screens};
use nkb_app::ports::Settings;
use nkb_app::{KeptSettings, SettingsMessage};
use nkb_core::hotkeys::{Bindings, HotkeyAction};
use slint::{ComponentHandle, PlatformError};

use crate::on_request::open_beside;
use crate::{Palette, corner, focus, header_links, live, place, room};

/// What [`stand`] found out about the palette's place.
pub(super) struct Place {
    /// Whether a place was remembered for this layout of screens and is on
    /// one of them. Without one the palette opens in the corner (`corner`).
    pub(super) remembered: bool,
    /// The sentence about a remembered place that is off every screen now.
    pub(super) said: Option<SettingsMessage>,
}

/// Where the palette stands, and where the windows it opens stand: the place
/// the tester left it on this layout of screens (UX7), and beside it for the
/// windows opened on request (the owner's point 3, 2026-11-16).
///
/// After the window is built, because from then on the process sees physical
/// pixels (`nkb_adapters::screens`), and before it is shown, because the
/// backend keeps a place given to a window not yet created and creates it
/// there (i-slint-backend-winit 1.18.1, `set_position`).
pub(super) fn stand(palette: &Palette, settings: &KeptSettings) -> Place {
    let (place, said) = settings.position_on(screens::layout().as_ref());
    if let Some(at) = place {
        palette.window().set_position(place::restore(at));
    }
    open_beside(palette);
    Place {
        remembered: place.is_some(),
        said,
    }
}

/// Every word of the palette that does not come with a view - at start, and
/// again when the windows speak another language (`D224`). The words naming the
/// shortcuts come with the view of that change.
pub(super) fn label(palette: &Palette) {
    palette.set_window_title(i18n::label(PaletteLabel::Title).into());
    // The clipboard bar's words come with each view, because two conditions
    // share the bar and say different things (`D72`) - see `live::View`.
    live::label_shortcut_list(palette);
    // The pack's name opens the main window when clicked, and UI Automation
    // names that click with the words the hint bar gives the shortcut.
    palette.set_open_packs_label(i18n::action_name(HotkeyAction::OpenPacks).into());
    // The link under the hint bar opens the shortcuts window (K5.5), and those
    // in the header two pages and three windows.
    header_links::show(palette);
    // The value band's heading: since UX-GUI-001 the band of the next value
    // stands above it, and two values on screen need telling apart.
    palette.set_last_sent_label(i18n::label(PaletteLabel::LastSent).into());
    palette.set_last_sent_action(i18n::label(PaletteLabel::LastSentAction).into());
    // The Copy buttons beside the next value, the last one sent and its
    // report block (`D98`, `D121`), and the word each says after a copy.
    live::label_copies(palette);
    // The two switches under the hint bar (point 2), and the way out of
    // clipboard mode on the standing bar (`D99`).
    live::label_switches(palette);
    palette.set_turn_off_label(i18n::label(PaletteLabel::TurnOff).into());
    palette.set_turn_off_action(i18n::label(PaletteLabel::TurnOffClipboard).into());
    // The button at the end of the pack band, in both states (`UX-GUI-004`).
    palette.set_collapse_label(i18n::label(PaletteLabel::Collapse).into());
    palette.set_expand_label(i18n::label(PaletteLabel::Expand).into());
    // The button of a palette that draws its own frame (`own_frame`), which
    // is drawn nowhere else.
    palette.set_close_label(i18n::label(PaletteLabel::ClosePalette).into());
}

/// The state the palette starts in, before its first view - set once, before
/// the window is shown.
pub(super) fn start(palette: &Palette, bindings: &Bindings, settings: &Settings) {
    // The words naming the shortcuts come from the table of this run, by the
    // same function the worker uses when the table changes.
    live::show_legend(palette, live::legend(bindings));
    // Under a heading that folds them, open on a first run (`D123`).
    live::start_shortcut_list(palette, settings);
    // The last value folded at every start, opened by a click on its heading
    // (point 7) - and the report block under it the same way (`D121`).
    live::wire_folds(palette);
    // Expanded at first run, with the hints up and nothing sent yet -
    // `ux-spec.md` 5.1 - and as the tester left it on every run after that.
    // The worker fills the pack and the counter, because the sequence that
    // knows them lives over there.
    palette.set_compact(live::starts_compact(settings));
    palette.set_has_value(false);
    // How a typed value meets the field, from the first frame (`D101`): the
    // worker starts from the same answer and says it again with its first view.
    live::show_clearing(palette, live::starts_clearing(settings));
}

/// Shows the palette and makes it refuse the keyboard - the two belong
/// together, because the handle `focus` waits for exists only once the window
/// is shown, and a palette that took the keyboard would take it from the field
/// under test (`D62`). Called once per run, never after a hide (`OBS-80`).
///
/// `remembered` is whether it has a place already ([`Place`]).
pub(super) fn show(
    palette: &Palette,
    kept: KeptFocus,
    standing: &focus::Standing,
    remembered: bool,
) -> Result<(), PlatformError> {
    if remembered {
        palette.show()?;
    } else {
        corner::show_in(palette)?;
    }
    // The room its screen has for it, now that it stands somewhere, and again
    // whenever its content wants another height (`D190`).
    room::fit_palette(palette);
    palette.on_content_resized({
        let palette = palette.as_weak();
        move || {
            if let Some(palette) = palette.upgrade() {
                room::fit_palette(&palette);
            }
        }
    });
    // And at every move on Linux, where the window manager places the window
    // after this first fit (`palette.slint` says why).
    #[cfg(target_os = "linux")]
    room::refit_on_move(palette);
    focus::refuse_focus(palette, kept, standing, || {});
    // A click takes the front on macOS all the same, and is answered (`focus`).
    #[cfg(target_os = "macos")]
    focus::hand_back_on_press(palette, standing);
    Ok(())
}

/// A line into the palette's message band, for a window that has something to
/// say after it closed - the main window and the shortcuts window alike.
pub(super) fn say_in(palette: &Palette) -> Box<dyn Fn(String)> {
    let palette = palette.as_weak();
    Box::new(move |line| {
        if let Some(palette) = palette.upgrade() {
            live::say_now(&palette, line);
        }
    })
}
