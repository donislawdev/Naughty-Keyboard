//! What a window of the rebuilt interface is given before it is shown: the
//! colours of the theme, the two sizes, and what draws a code in a colour of its
//! own (`D228`).
//!
//! A global of the view language lives apart in every window, so each window is
//! dressed when it is made and again when a choice in the settings changes. One
//! function does it, for a window of any kind.

use std::fmt::Write as _;

use nkb_adapters::appearance::theme_now;
use nkb_adapters::coded::{MARK, MARK_END, unmarked};
use nkb_adapters::settings_page::Chosen;
use nkb_adapters::theme::{Colour, Roles, Theme, USUAL_SIZE};
use slint::{Color, ComponentHandle, Global, StyledText};

use crate::look::{ColorSet, Preview, Theme as WindowTheme};
use crate::title_bar;

/// How the windows look now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub theme: Theme,
    /// The size of the text and the size of everything, in per cent of the usual
    /// one.
    pub text_size: u16,
    pub window_size: u16,
}

impl Look {
    #[must_use]
    pub const fn usual(theme: Theme) -> Self {
        Self {
            theme,
            text_size: USUAL_SIZE,
            window_size: USUAL_SIZE,
        }
    }

    /// The look a person chose, and what stands for a choice they did not make:
    /// the theme the system asks for, at the usual sizes.
    #[must_use]
    pub fn of(chosen: &Chosen) -> Self {
        Self {
            theme: theme_now(chosen.theme.as_deref()),
            text_size: chosen.text_size.unwrap_or(USUAL_SIZE),
            window_size: chosen.window_size.unwrap_or(USUAL_SIZE),
        }
    }
}

/// Puts `look` on `window`.
pub fn dress<W>(window: &W, look: Look)
where
    W: ComponentHandle,
    for<'a> WindowTheme<'a>: Global<'a, W>,
    for<'a> Preview<'a>: Global<'a, W>,
{
    let share = |size: u16| f32::from(size) / f32::from(USUAL_SIZE);
    let theme = window.global::<WindowTheme<'_>>();
    theme.set_colors(colours(&look.theme.roles));
    theme.set_mono(look.theme.mono);
    theme.set_round(look.theme.round);
    theme.set_lined(look.theme.lined);
    theme.set_scale(share(look.window_size));
    theme.set_text_scale(share(look.text_size));
    window
        .global::<Preview<'_>>()
        .on_of(|marked, colour| styled(&marked, colour));
    title_bar::follow(window.window(), &look.theme);
}

const fn colour(rgb: Colour) -> Color {
    Color::from_argb_encoded(0xFF00_0000 | rgb)
}

/// The colours of a theme as a window takes them - its own, and those of the
/// themes it offers.
pub(crate) const fn colours(roles: &Roles) -> ColorSet {
    ColorSet {
        ground: colour(roles.ground),
        side: colour(roles.side),
        page: colour(roles.page),
        card: colour(roles.card),
        field: colour(roles.field),
        sample: colour(roles.sample),
        hover: colour(roles.hover),
        selected: colour(roles.selected),
        line: colour(roles.line),
        outline: colour(roles.outline),
        text: colour(roles.text),
        text_second: colour(roles.text_second),
        text_third: colour(roles.text_third),
        accent: colour(roles.accent),
        accent_hover: colour(roles.accent_hover),
        accent_text: colour(roles.accent_text),
        on_accent: colour(roles.on_accent),
        good: colour(roles.good),
        warn: colour(roles.warn),
        warn_ground: colour(roles.warn_ground),
        bad: colour(roles.bad),
        bad_ground: colour(roles.bad_ground),
        unseen: colour(roles.unseen),
        heart: colour(roles.heart),
    }
}

/// A line with marks (`coded.rs`) as text that has the marked parts in `colour`.
///
/// 🔴 The only way in to coloured text is markdown, and the line is a pack's: a
/// name with `**` or `<font` in it must come out as those very characters. So
/// every ASCII mark of punctuation is escaped, which markdown allows for all of
/// them, and nothing in the line is left for it to read. Its rules about spaces
/// go the same way: one that it would drop is written as a space it keeps.
fn styled(marked: &str, colour: Color) -> StyledText {
    let mut text = String::with_capacity(marked.len() * 2);
    let mut letters = marked.chars().peekable();
    let mut after_a_letter = false;
    while let Some(c) = letters.next() {
        let kept = after_a_letter && letters.peek().is_some_and(|next| !next.is_whitespace());
        after_a_letter = false;
        match c {
            MARK => {
                let (red, green, blue) = (colour.red(), colour.green(), colour.blue());
                // Writing into a string cannot fail.
                let _ = write!(text, "<font color=\"#{red:02x}{green:02x}{blue:02x}\">");
            }
            MARK_END => text.push_str("</font>"),
            ' ' if kept => text.push(' '),
            c if c.is_whitespace() || c.is_control() => text.push('\u{A0}'),
            c => {
                if c.is_ascii_punctuation() {
                    text.push('\\');
                }
                text.push(c);
                after_a_letter = true;
            }
        }
    }
    StyledText::from_markdown(&text)
        .unwrap_or_else(|_| StyledText::from_plain_text(&unmarked(marked)))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const RED: Color = Color::from_rgb_u8(255, 0, 0);

    /// The text a line must come out as, with nothing in it read as a format.
    fn plain(line: &str) -> StyledText {
        StyledText::from_plain_text(line)
    }

    /// Spaces apart, which the function may write as others of the same width.
    fn spaces_alike(text: &str) -> String {
        text.chars()
            .map(|c| if c.is_whitespace() { '\u{A0}' } else { c })
            .collect()
    }

    #[test]
    fn a_name_that_looks_like_a_format_stays_the_name() {
        for name in [
            "**bold** _and_ ~~gone~~ `code`",
            "<font color=\"#ff0000\">red</font> &amp; <b>",
            "# heading",
            "1. first",
            "- item",
            "[a](https://example.com) ![b](c)",
            "a\\*b",
            "||||",
            "---",
            "https://example.com/?a=b&c=d",
        ] {
            assert_eq!(styled(name, RED), plain(name), "{name}");
        }
    }

    #[test]
    fn a_marked_part_has_a_colour_and_the_rest_has_none() {
        let line = format!("a{MARK}\\u{{200B}}{MARK_END}b");
        let coloured = styled(&line, RED);
        assert_ne!(coloured, plain("a\\u{200B}b"), "the code is drawn apart");
        assert_ne!(coloured, styled(&line, Color::from_rgb_u8(0, 0, 255)));
    }

    proptest! {
        #[test]
        fn no_text_is_ever_read_as_a_format(line in "[ -~\u{A0}\u{17C}\u{4E2D}\u{E9}]{1,60}") {
            let line = spaces_alike(&line);
            prop_assert_eq!(styled(&line, RED), plain(&line));
        }
    }

    /// The canary: the line given to markdown as it is comes out as something
    /// else.
    #[test]
    fn an_unescaped_name_would_be_read() {
        let name = "**bold**";
        assert_ne!(StyledText::from_markdown(name), Ok(plain(name)));
    }
}
