//! The themes of the windows, as data: which colour does which job, and the few
//! things about a shape that a theme decides.
//!
//! # Why a table, and why here
//!
//! A view names a job - the text, a field, the one accent - and never a colour
//! (document 13). The table stands outside the views because more than one face
//! of the program reads it: the windows today, and the terminal interface that
//! is planned next. No toolkit is named here, so either can take it.
//!
//! A new theme is one entry of [`THEMES`] and its name in the settings page.
//! The test below holds every pair of colours that meets on the screen to the
//! contrast WCAG 2.2 asks for, in every theme, so a colour picked by eye cannot
//! make a sentence hard to read.

/// A colour as `0xRRGGBB`.
pub type Colour = u32;

/// Every job a colour does. A view knows these names and nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roles {
    // Surfaces, from the furthest back to the nearest.
    pub ground: Colour,
    pub side: Colour,
    pub page: Colour,
    pub card: Colour,
    /// What a person types into.
    pub field: Colour,
    /// What a value is shown on.
    pub sample: Colour,
    pub hover: Colour,
    pub selected: Colour,
    /// Parts two things that belong together.
    pub line: Colour,
    /// The edge of a control, which has to be seen on its own.
    pub outline: Colour,
    pub text: Colour,
    pub text_second: Colour,
    pub text_third: Colour,
    /// The one accent: a button's ground, and the same accent as letters.
    pub accent: Colour,
    pub accent_hover: Colour,
    pub accent_text: Colour,
    pub on_accent: Colour,
    pub good: Colour,
    pub warn: Colour,
    pub warn_ground: Colour,
    pub bad: Colour,
    pub bad_ground: Colour,
    /// The codes that stand for characters nobody can see.
    pub unseen: Colour,
    /// The heart of the support link, and nothing else.
    pub heart: Colour,
}

/// One theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    /// Its name in the settings file. A public name (untouchable rule 3).
    pub id: &'static str,
    pub roles: Roles,
    /// Whether every text is in the typeface of values.
    pub mono: bool,
    /// How much of a rounded corner stays: 1 is all of it, 0 a sharp one.
    pub round: f32,
    /// Whether two surfaces are parted by a line, because their colours alone
    /// do not part them.
    pub lined: bool,
}

/// The theme high contrast uses, and the one a first run opens in.
pub const HIGH_CONTRAST: &str = "contrast";
pub const DEFAULT: &str = "dark";

/// Every theme, in the order the settings page shows them.
pub const THEMES: [Theme; 7] = [
    // The one a first run opens in.
    Theme {
        id: "dark",
        roles: Roles {
            ground: 0x0f_1116,
            side: 0x14_171d,
            page: 0x1a_1d24,
            card: 0x22_2630,
            field: 0x0d_0f13,
            sample: 0x0d_0f13,
            hover: 0x2a_2f3b,
            selected: 0x27_3350,
            line: 0x2c_323e,
            outline: 0x6b_7690,
            text: 0xec_eff5,
            text_second: 0xb6_bfce,
            text_third: 0x95_a0b3,
            accent: 0x7a_a2f7,
            accent_hover: 0x98_b8ff,
            accent_text: 0x9d_bbff,
            on_accent: 0x0b_1530,
            good: 0x8f_d694,
            warn: 0xe8_b768,
            warn_ground: 0x33_2a1a,
            bad: 0xff_9790,
            bad_ground: 0x3a_2224,
            unseen: 0xc6_a8ff,
            heart: 0xff_6b8a,
        },
        mono: false,
        round: 1.0,
        lined: false,
    },
    Theme {
        id: "light",
        roles: Roles {
            ground: 0xe6_eaf0,
            side: 0xf1_f4f8,
            page: 0xff_ffff,
            card: 0xf3_f5f9,
            field: 0xff_ffff,
            sample: 0xed_f1f6,
            hover: 0xe4_e9f1,
            selected: 0xdb_e6ff,
            line: 0xd9_dfe8,
            outline: 0x7c_879a,
            text: 0x13_1822,
            text_second: 0x40_4b5e,
            text_third: 0x56_6176,
            accent: 0x2a_5bd0,
            accent_hover: 0x1f_4bb4,
            accent_text: 0x24_52be,
            on_accent: 0xff_ffff,
            good: 0x0c_6e3c,
            warn: 0x84_4d00,
            warn_ground: 0xfd_f0d9,
            bad: 0xb0_231c,
            bad_ground: 0xfc_e8e6,
            unseen: 0x65_3abd,
            heart: 0xd1_2a55,
        },
        mono: false,
        round: 1.0,
        lined: false,
    },
    Theme {
        id: "green",
        roles: Roles {
            ground: 0x10_1214,
            side: 0x16_191c,
            page: 0x1b_1f23,
            card: 0x23_282d,
            field: 0x0d_0f11,
            sample: 0x0d_0f11,
            hover: 0x2a_3036,
            selected: 0x2c_3726,
            line: 0x2d_3339,
            outline: 0x6c_7681,
            text: 0xee_f1f4,
            text_second: 0xb8_c0ca,
            text_third: 0x97_a1ad,
            accent: 0xa5_d65a,
            accent_hover: 0xb7_e36f,
            accent_text: 0xb4_e06c,
            on_accent: 0x14_200a,
            good: 0x6f_d3a8,
            warn: 0xf0_b45c,
            warn_ground: 0x33_291a,
            bad: 0xff_8f85,
            bad_ground: 0x3a_2220,
            unseen: 0xc9_a7ff,
            heart: 0xff_6b8a,
        },
        mono: false,
        round: 1.0,
        lined: false,
    },
    Theme {
        id: "plum",
        roles: Roles {
            ground: 0x15_0f1c,
            side: 0x1b_1424,
            page: 0x22_1a2d,
            card: 0x2c_223a,
            field: 0x12_0c18,
            sample: 0x12_0c18,
            hover: 0x35_2946,
            selected: 0x47_2a4c,
            line: 0x39_2d4a,
            outline: 0x81_7096,
            text: 0xf4_eef8,
            text_second: 0xc9_bcd6,
            text_third: 0xa9_9aba,
            accent: 0xf2_94c4,
            accent_hover: 0xff_b0d6,
            accent_text: 0xff_abd3,
            on_accent: 0x33_0b20,
            good: 0x8a_d8a8,
            warn: 0xf0_bd6e,
            warn_ground: 0x3a_2a1e,
            bad: 0xff_9a94,
            bad_ground: 0x42_1f2c,
            unseen: 0x9c_c6ff,
            heart: 0xff_5f7e,
        },
        mono: false,
        round: 1.0,
        lined: false,
    },
    Theme {
        id: "sand",
        roles: Roles {
            ground: 0xea_dfcc,
            side: 0xf2_e9d9,
            page: 0xfb_f6ec,
            card: 0xf3_ead9,
            field: 0xff_fcf5,
            sample: 0xf0_e6d3,
            hover: 0xe9_dec9,
            selected: 0xf5_d9bd,
            line: 0xdf_d2ba,
            outline: 0x8c_7c62,
            text: 0x2a_2117,
            text_second: 0x55_4734,
            text_third: 0x67_5742,
            accent: 0xa8_451c,
            accent_hover: 0x8f_3712,
            accent_text: 0x93_3a13,
            on_accent: 0xff_ffff,
            good: 0x2c_6530,
            warn: 0x7c_4a00,
            warn_ground: 0xfa_e6bf,
            bad: 0xa3_241c,
            bad_ground: 0xfa_ddd3,
            unseen: 0x66_3f9e,
            heart: 0xc2_2a4a,
        },
        mono: false,
        round: 1.0,
        lined: false,
    },
    // Every text in the typeface of values, sharp corners, and lines where the
    // others part two surfaces by their colour alone.
    Theme {
        id: "terminal",
        roles: Roles {
            ground: 0x05_0805,
            side: 0x07_0b07,
            page: 0x0a_0f0a,
            card: 0x10_1810,
            field: 0x03_0503,
            sample: 0x03_0503,
            hover: 0x16_2416,
            selected: 0x12_3a1c,
            line: 0x1f_4a28,
            outline: 0x3f_8a50,
            text: 0xb6_ffc4,
            text_second: 0x7d_e391,
            text_third: 0x5c_b870,
            accent: 0x4d_f07a,
            accent_hover: 0x8d_ffab,
            accent_text: 0x6b_ff92,
            on_accent: 0x02_1a08,
            good: 0x4d_f07a,
            warn: 0xff_c94d,
            warn_ground: 0x2a_2208,
            bad: 0xff_8278,
            bad_ground: 0x32_1210,
            unseen: 0x7c_e0ff,
            heart: 0xff_7d92,
        },
        mono: true,
        round: 0.0,
        lined: true,
    },
    // Turns on by itself when the system uses high contrast, and on Windows takes
    // the colours the person chose there ([`Roles::of_system`]).
    Theme {
        id: "contrast",
        roles: Roles {
            ground: 0x00_0000,
            side: 0x00_0000,
            page: 0x00_0000,
            card: 0x00_0000,
            field: 0x00_0000,
            sample: 0x00_0000,
            hover: 0x1f_1f1f,
            selected: 0x00_3a5c,
            line: 0x8a_8a8a,
            outline: 0xff_ffff,
            text: 0xff_ffff,
            text_second: 0xff_ffff,
            text_third: 0xe0_e0e0,
            accent: 0xff_ff00,
            accent_hover: 0xff_ffff,
            accent_text: 0xff_ff00,
            on_accent: 0x00_0000,
            good: 0x3f_f23f,
            warn: 0xff_ff00,
            warn_ground: 0x00_0000,
            bad: 0xff_9a9a,
            bad_ground: 0x00_0000,
            unseen: 0xe6_b3ff,
            heart: 0xff_7d9b,
        },
        mono: false,
        round: 1.0,
        lined: true,
    },
];

/// The sizes of the text alone, in percent - the letters and the lines they
/// stand in, while icons and gaps stay as they are.
pub const TEXT_SIZES: [u16; 5] = [90, 100, 115, 130, 150];

/// The sizes of everything together, in percent, on top of the scale of the
/// system.
pub const WINDOW_SIZES: [u16; 6] = [80, 90, 100, 110, 125, 150];

/// The size both start with.
pub const USUAL_SIZE: u16 = 100;

/// The theme with this name, exactly as [`THEMES`] writes it.
#[must_use]
pub fn theme_named(id: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|theme| theme.id == id)
}

/// The theme the windows are drawn in: the high contrast one while the system
/// uses high contrast, else the one the person chose, else the usual one.
#[must_use]
pub fn theme_in_effect(chosen: Option<&str>, high_contrast: bool) -> &'static Theme {
    let asked = if high_contrast {
        Some(HIGH_CONTRAST)
    } else {
        chosen
    };
    asked.and_then(theme_named).unwrap_or(&THEMES[0])
}

/// The colours of a person's high contrast theme, as Windows names them:
/// six of the eight a browser hands a page in its forced colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemColours {
    pub window: Colour,
    pub window_text: Colour,
    pub button_text: Colour,
    pub highlight: Colour,
    pub highlight_text: Colour,
    /// The colour of a link.
    pub link: Colour,
}

impl Roles {
    /// The roles in the colours the person chose for high contrast.
    ///
    /// Every surface is the window, since the person asked for one ground, and
    /// what stands out does it by the one pair of colours made for that. What a
    /// colour alone would say is said in words beside it as well, so good, warn
    /// and bad may all be the text.
    #[must_use]
    pub const fn of_system(colours: SystemColours) -> Self {
        let SystemColours {
            window,
            window_text,
            highlight,
            highlight_text,
            link,
            button_text,
        } = colours;
        Self {
            ground: window,
            side: window,
            page: window,
            card: window,
            field: window,
            sample: window,
            hover: window,
            selected: window,
            line: window_text,
            outline: button_text,
            text: window_text,
            text_second: window_text,
            text_third: window_text,
            accent: highlight,
            accent_hover: highlight,
            accent_text: link,
            on_accent: highlight_text,
            good: window_text,
            warn: window_text,
            warn_ground: window,
            bad: window_text,
            bad_ground: window,
            unseen: link,
            heart: window_text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How bright a colour is to the eye, from 0 to 1 (WCAG 2.2, relative
    /// luminance).
    fn luminance(colour: Colour) -> f64 {
        let channel = |shift: u32| {
            let value = f64::from((colour >> shift) & 0xff) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    }

    fn contrast(one: Colour, other: Colour) -> f64 {
        let (one, other) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    /// What WCAG asks for text, and for an edge or a picture that has to be
    /// seen.
    const TEXT: f64 = 4.5;
    const EDGE: f64 = 3.0;

    /// Every pair of colours that meets on the screen, with the contrast it
    /// needs.
    fn pairs(r: &Roles) -> Vec<(String, Colour, Colour, f64)> {
        let surfaces = [
            ("ground", r.ground),
            ("side", r.side),
            ("page", r.page),
            ("card", r.card),
            ("sample", r.sample),
            ("hover", r.hover),
            ("selected", r.selected),
        ];
        let mut pairs = Vec::new();
        for (name, colour) in [
            ("text", r.text),
            ("text_second", r.text_second),
            ("text_third", r.text_third),
            ("accent_text", r.accent_text),
        ] {
            pairs.extend(
                surfaces.map(|(on, ground)| (format!("{name} on {on}"), colour, ground, TEXT)),
            );
        }
        for (name, colour) in [
            ("good", r.good),
            ("warn", r.warn),
            ("bad", r.bad),
            ("unseen", r.unseen),
        ] {
            for (on, ground) in [("page", r.page), ("card", r.card)] {
                pairs.push((format!("{name} on {on}"), colour, ground, TEXT));
            }
        }
        let mut pair = |name: &str, one: Colour, other: Colour, needs: f64| {
            pairs.push((name.to_owned(), one, other, needs));
        };
        pair("text on warn_ground", r.text, r.warn_ground, TEXT);
        pair("text on bad_ground", r.text, r.bad_ground, TEXT);
        pair("on_accent on accent", r.on_accent, r.accent, TEXT);
        pair(
            "on_accent on accent_hover",
            r.on_accent,
            r.accent_hover,
            TEXT,
        );
        pair("accent on page", r.accent, r.page, EDGE);
        pair("outline on page", r.outline, r.page, EDGE);
        pair("outline on field", r.outline, r.field, EDGE);
        pair("heart on ground", r.heart, r.ground, EDGE);
        pair("heart on hover", r.heart, r.hover, EDGE);
        pairs
    }

    fn hard_to_read(theme: &str, roles: &Roles) -> Vec<String> {
        pairs(roles)
            .into_iter()
            .filter(|(_, one, other, needs)| contrast(*one, *other) < *needs)
            .map(|(pair, one, other, needs)| {
                format!(
                    "{theme}: {pair} is {:.2}, needs {needs}",
                    contrast(one, other)
                )
            })
            .collect()
    }

    #[test]
    fn every_theme_can_be_read() {
        // The measurement itself, on the two ends of the scale and on a pair
        // published with its answer: #767676 on white is 4.54.
        assert!((contrast(0xff_ffff, 0x00_0000) - 21.0).abs() < 0.001);
        assert!((contrast(0x76_7676, 0xff_ffff) - 4.54).abs() < 0.01);
        // And a planted fault is found.
        let faint = Roles {
            text_third: THEMES[0].roles.page,
            ..THEMES[0].roles
        };
        assert!(!hard_to_read("planted", &faint).is_empty());

        let problems: Vec<String> = THEMES
            .iter()
            .flat_map(|theme| hard_to_read(theme.id, &theme.roles))
            .collect();
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn a_theme_is_found_by_its_name_and_no_two_share_one() {
        for theme in &THEMES {
            assert_eq!(theme_named(theme.id), Some(theme));
            assert_eq!(
                THEMES.iter().filter(|other| other.id == theme.id).count(),
                1,
                "{}",
                theme.id
            );
        }
        assert_eq!(theme_named("Dark"), None);
        assert_eq!(THEMES[0].id, DEFAULT);
    }

    #[test]
    fn high_contrast_of_the_system_wins_over_the_choice() {
        assert_eq!(theme_in_effect(None, false).id, DEFAULT);
        assert_eq!(theme_in_effect(Some("sand"), false).id, "sand");
        assert_eq!(theme_in_effect(Some("no-such-theme"), false).id, DEFAULT);
        assert_eq!(theme_in_effect(Some("sand"), true).id, HIGH_CONTRAST);
    }

    /// The colours of the two high contrast themes Windows ships that are the
    /// furthest apart, one on black and one on white.
    #[test]
    fn the_colours_of_the_system_can_be_read_too() {
        for (name, colours) in [
            (
                "night sky",
                SystemColours {
                    window: 0x00_0000,
                    window_text: 0xff_ffff,
                    button_text: 0xff_ee32,
                    highlight: 0xd6_b4fd,
                    highlight_text: 0x2b_2b2b,
                    link: 0x80_80ff,
                },
            ),
            (
                "desert",
                SystemColours {
                    window: 0xff_faef,
                    window_text: 0x3d_3d3d,
                    button_text: 0x20_2020,
                    highlight: 0x90_3909,
                    highlight_text: 0xff_f5e3,
                    link: 0x00_5b70,
                },
            ),
        ] {
            let problems = hard_to_read(name, &Roles::of_system(colours));
            assert!(problems.is_empty(), "{}", problems.join("\n"));
        }
    }
}
