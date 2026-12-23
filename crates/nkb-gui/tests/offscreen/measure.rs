//! What a rendered window shows, measured on its pixels - one copy of each
//! measure for every test that looks at a window.

use super::Pixel;
use std::ops::Range;

/// A colour as the tokens name it.
pub type Rgb = (u8, u8, u8);

/// The colour of the pixel at `x`, `y` of a buffer `width` pixels wide.
pub fn pixel(buffer: &[Pixel], width: u32, x: u32, y: u32) -> Rgb {
    let p = buffer[(y * width + x) as usize];
    (p.r, p.g, p.b)
}

/// Rows of the first `height` where a run of at least `run` pixels of `colour`
/// stands side by side - a GROUND of the colour, which a frame, an edge or a
/// caret two pixels wide is not.
pub fn ground_rows(buffer: &[Pixel], width: u32, height: u32, colour: Rgb, run: u32) -> Vec<u32> {
    (0..height)
        .filter(|&y| {
            let mut longest = 0;
            let mut now = 0;
            for x in 0..width {
                if pixel(buffer, width, x, y) == colour {
                    now += 1;
                    longest = longest.max(now);
                } else {
                    now = 0;
                }
            }
            longest >= run
        })
        .collect()
}

/// Rows on which something is drawn in the outer half of the right gutter.
/// Within it every row is one colour, its ground: a letter there is a word that
/// did not wrap.
pub fn inked_gutter(buffer: &[Pixel], width: u32, height: u32, gutter: u32) -> Vec<u32> {
    (0..height)
        .filter(|&y| {
            let ground = pixel(buffer, width, width - 1, y);
            (width - gutter / 2..width).any(|x| pixel(buffer, width, x, y) != ground)
        })
        .collect()
}

/// The rows of the buffer between the header and the footer - where the ground
/// at the window's left edge is the plain `surface`. The chrome bands stand on a
/// ground of their own, so this finds the content without knowing its offsets.
pub fn content(buffer: &[Pixel], width: u32, height: u32, surface: Rgb) -> Range<u32> {
    let plain = |y: u32| pixel(buffer, width, 1, y) == surface;
    let top = (0..height)
        .find(|&y| plain(y))
        .expect("the window has a content area");
    let bottom = (top..height)
        .find(|&y| !plain(y))
        .expect("the footer stands below the content");
    top..bottom
}

/// Bands of rows holding anything but the `surface`, left to right inside the
/// content's padding - one band per drawn line of the list when the intro and
/// the messages are empty.
pub fn ink_bands(buffer: &[Pixel], width: u32, rows: Range<u32>, surface: Rgb) -> Vec<Range<u32>> {
    let inked = |y: u32| (2..width - 2).any(|x| pixel(buffer, width, x, y) != surface);
    let mut bands = Vec::new();
    let mut start = None;
    for y in rows.clone() {
        match (inked(y), start) {
            (true, None) => start = Some(y),
            (false, Some(from)) => {
                bands.push(from..y);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        bands.push(from..rows.end);
    }
    bands
}
