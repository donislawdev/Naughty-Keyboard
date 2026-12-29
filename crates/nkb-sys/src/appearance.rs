//! What the system asks of the way windows look.
//!
//! Two questions, both on Windows: whether a high-contrast theme is on, and
//! which colours the person chose for it. Under high contrast those colours are
//! the point, so the windows take them (`D53`) and the title bar is left to the
//! system (`OBS-263`).

/// Whether a high-contrast theme is on: `SPI_GETHIGHCONTRAST` with
/// `HCF_HIGHCONTRASTON` (Microsoft Learn, `HIGHCONTRASTW`). A read the system
/// refuses counts as off.
#[cfg(windows)]
#[must_use]
pub fn high_contrast() -> bool {
    use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW};

    let Ok(size) = u32::try_from(size_of::<HIGHCONTRASTW>()) else {
        return false;
    };
    let mut answer = HIGHCONTRASTW {
        cbSize: size,
        ..HIGHCONTRASTW::default()
    };
    // `answer` is a `HIGHCONTRASTW` with its size written in it and in the
    // second argument, as the call requires. Nothing is written to the settings.
    let read =
        unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, (&raw mut answer).cast(), 0) };
    read != 0 && answer.dwFlags & HCF_HIGHCONTRASTON != 0
}

/// The colours the system draws windows in, each as `0xRRGGBB`. Under high
/// contrast they are the ones the person chose.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowColours {
    pub window: u32,
    pub window_text: u32,
    pub button_text: u32,
    pub highlight: u32,
    pub highlight_text: u32,
    /// The colour of a link.
    pub link: u32,
}

/// The colours the system draws windows in now (`GetSysColor`, Microsoft
/// Learn). The six named here are among the ones Windows 10 and 11 still
/// support.
#[cfg(windows)]
#[must_use]
pub fn window_colours() -> WindowColours {
    use windows_sys::Win32::Graphics::Gdi::{
        COLOR_BTNTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_HOTLIGHT, COLOR_WINDOW,
        COLOR_WINDOWTEXT, GetSysColor,
    };

    // The call takes a number and gives a number back, and reads nothing else.
    let colour = |which| as_rgb(unsafe { GetSysColor(which) });
    WindowColours {
        window: colour(COLOR_WINDOW),
        window_text: colour(COLOR_WINDOWTEXT),
        button_text: colour(COLOR_BTNTEXT),
        highlight: colour(COLOR_HIGHLIGHT),
        highlight_text: colour(COLOR_HIGHLIGHTTEXT),
        link: colour(COLOR_HOTLIGHT),
    }
}

/// A `COLORREF`, which holds blue in front of green and red, as `0xRRGGBB`.
#[cfg(windows)]
const fn as_rgb(colour: u32) -> u32 {
    (colour & 0xff) << 16 | (colour & 0xff00) | (colour >> 16) & 0xff
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_colour_of_the_system_is_turned_the_right_way_round() {
        // COLORREF is 0x00BBGGRR.
        assert_eq!(as_rgb(0x00_00ff), 0xff_0000);
        assert_eq!(as_rgb(0x00_ff00), 0x00_ff00);
        assert_eq!(as_rgb(0xff_0000), 0x00_00ff);
        assert_eq!(as_rgb(0x12_3456), 0x56_3412);
    }

    #[test]
    fn the_text_of_a_window_differs_from_its_ground() {
        let colours = window_colours();
        assert_ne!(colours.window, colours.window_text);
    }
}
