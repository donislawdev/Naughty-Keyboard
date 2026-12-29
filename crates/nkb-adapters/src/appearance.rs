//! What the system asks of the way windows look, for the window layer.
//!
//! The answer comes from `nkb-sys`. No port: there is one way to ask and no
//! second one to swap in, the same reasoning as `screens` (`D88`).

use crate::theme::{Theme, theme_in_effect};

/// Whether a high-contrast theme is on (`nkb_sys::appearance`), so that the
/// title bar of the program's windows is left to the system (`OBS-263`) and the
/// windows are drawn in the person's own colours (`D53`).
///
/// Asked of Windows only. macOS and Linux have no such theme with colours of
/// its own, so there it is chosen in the settings like any other.
#[must_use]
pub fn high_contrast() -> bool {
    #[cfg(windows)]
    {
        nkb_sys::appearance::high_contrast()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// The theme the windows are drawn in now, for the one the person chose.
#[must_use]
pub fn theme_now(chosen: Option<&str>) -> Theme {
    let high_contrast = high_contrast();
    let theme = *theme_in_effect(chosen, high_contrast);
    if high_contrast {
        in_its_colours(theme)
    } else {
        theme
    }
}

/// The high contrast theme in the colours the person chose in the system.
#[cfg(windows)]
fn in_its_colours(theme: Theme) -> Theme {
    use crate::theme::{Roles, SystemColours};

    let now = nkb_sys::appearance::window_colours();
    let roles = Roles::of_system(SystemColours {
        window: now.window,
        window_text: now.window_text,
        button_text: now.button_text,
        highlight: now.highlight,
        highlight_text: now.highlight_text,
        link: now.link,
    });
    Theme { roles, ..theme }
}

#[cfg(not(windows))]
const fn in_its_colours(theme: Theme) -> Theme {
    theme
}
