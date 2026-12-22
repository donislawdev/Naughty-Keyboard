//! The foot of the panel - the palette's header links GitHub, Donate and
//! About, without Tools, which the extension has not - the two pages the
//! first two open in a tab, and the About window drawn over the panel, as the
//! program's About window says it (`D209`).
//!
//! 🔴 The one place in the extension that names an address. A script never
//! holds one - `extension/build.py` verify refuses `https://` in every script
//! it ships - but names a link, and [`page_of`] gives the link's page: one of
//! the two the palette's links open, which a test holds to
//! `crates/nkb-gui/src/header_links.rs`. The browser makes the connection,
//! on the tester's click, as for the palette's links.

use nkb_adapters::about;
use nkb_adapters::i18n::{self, AboutLabel, PaletteLabel, ToolsLabel};

use crate::json::{self, Object};
use crate::press;
use crate::state::Session;

/// The page the GitHub link opens: the project's repository, the address the
/// workspace manifest gives as `repository`.
pub const SOURCE_PAGE: &str = env!("CARGO_PKG_REPOSITORY");

/// The page the Donate link opens.
pub const SUPPORT_PAGE: &str = "https://donislawdev.com/support/";

/// The year the copyright names. The programs' builds say it
/// (`crates/nkb-cli/file_details.rs`), which this package's build cannot
/// include - it compiles the programs' resources - so a test holds the two to
/// each other.
const FIRST_YEAR: &str = "2026";

/// What a click on a link hands on, and the value the page of a link is named by.
const OPEN_PAGE: &str = "open-page";
const OPEN_ABOUT: &str = "about-open";
const OPEN_TOOLS: &str = "tools-open";
const SOURCE: &str = "source";
const SUPPORT: &str = "support";

/// The page the link named `link` opens, or none for any other name.
#[must_use]
pub fn page_of(link: &str) -> Option<&'static str> {
    match link {
        SOURCE => Some(SOURCE_PAGE),
        SUPPORT => Some(SUPPORT_PAGE),
        _ => None,
    }
}

/// The links at the foot of the panel as JSON for its view, in the order the
/// palette's header has them: the two that open a page, then Tools and About.
/// The drawn heart stands before Donate's words, as in the palette.
#[must_use]
pub fn links() -> String {
    let palette = i18n::label;
    json::array([
        link(
            palette(PaletteLabel::SourceCodeLink),
            OPEN_PAGE,
            SOURCE,
            false,
        ),
        link(palette(PaletteLabel::DonateLink), OPEN_PAGE, SUPPORT, true),
        link(i18n::tools_label(ToolsLabel::Link), OPEN_TOOLS, "", false),
        link(palette(PaletteLabel::AboutLink), OPEN_ABOUT, "", false),
    ])
}

fn link(label: &str, does: &str, value: &str, heart: bool) -> String {
    let made = Object::new()
        .text("label", label)
        .text("does", does)
        .text("value", value);
    if heart {
        made.flag("heart", true)
    } else {
        made
    }
    .close()
}

/// The About window as JSON for its view: the program's words and facts,
/// with the copyright of the year the programs' builds name.
#[must_use]
pub fn window() -> String {
    let facts = about::facts().into_iter().map(|(label, value)| {
        Object::new()
            .text("label", label)
            .text("value", &value)
            .close()
    });
    Object::new()
        .text("heading", i18n::about_label(AboutLabel::Heading))
        .text("summary", i18n::about_label(AboutLabel::Summary))
        .raw("facts", &json::array(facts))
        .text(
            "copyright",
            &i18n::about_copyright(FIRST_YEAR, &about::author()),
        )
        .text("warranty", i18n::about_label(AboutLabel::Warranty))
        .text("licence", i18n::about_label(AboutLabel::LicenceText))
        .text("close", i18n::about_label(AboutLabel::Close))
        .text("closeAction", i18n::about_label(AboutLabel::CloseAction))
        .close()
}

/// The session, saying the browser did not open the page of the link
/// `link` and naming the page, so the tester can type it - a click with no
/// effect is never a silence, as in the palette. A name of no page says
/// nothing new.
#[must_use]
pub fn page_failed(session: Session, link: &str) -> Session {
    match page_of(link) {
        Some(page) => press::said(
            session,
            vec![i18n::browser_did_not_open(&about::shown_address(page))],
        ),
        None => session,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One line of a source file of the workspace, found by what it starts
    /// with: empty when none does, which fails the comparison that reads it.
    fn line_of(source: &str, start: &str) -> String {
        source
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with(start))
            .unwrap_or_default()
            .to_owned()
    }

    /// The two pages are the palette's, so the links of both programs open
    /// the same pages: the address the palette's file names is the one here.
    #[test]
    fn the_links_open_the_pages_the_palette_s_links_open() {
        let palette = include_str!("../../nkb-gui/src/header_links.rs");
        assert_eq!(
            line_of(palette, "pub const SOURCE_PAGE"),
            format!("pub const SOURCE_PAGE: &str = \"{SOURCE_PAGE}\";")
        );
        assert_eq!(
            line_of(palette, "pub const SUPPORT_PAGE"),
            format!("pub const SUPPORT_PAGE: &str = \"{SUPPORT_PAGE}\";")
        );
    }

    #[test]
    fn the_copyright_names_the_year_the_programs_builds_name() {
        let build = include_str!("../../nkb-cli/file_details.rs");
        assert_eq!(
            line_of(build, "const FIRST_YEAR"),
            format!("const FIRST_YEAR: &str = \"{FIRST_YEAR}\";")
        );
    }

    #[test]
    fn a_link_names_its_page_and_nothing_else_names_one() {
        assert_eq!(page_of("source"), Some(SOURCE_PAGE));
        assert_eq!(page_of("support"), Some(SUPPORT_PAGE));
        assert_eq!(page_of(""), None);
        assert_eq!(page_of("https://example.invalid/"), None);
    }

    #[test]
    fn the_foot_holds_the_palette_s_links_in_the_palette_s_order() {
        assert_eq!(
            links(),
            concat!(
                r#"[{"label":"GitHub","does":"open-page","value":"source"},"#,
                r#"{"label":"Donate","does":"open-page","value":"support","heart":true},"#,
                r#"{"label":"Tools","does":"tools-open","value":""},"#,
                r#"{"label":"About","does":"about-open","value":""}]"#
            )
        );
    }

    #[test]
    fn the_window_says_what_the_program_s_about_window_says() {
        let window = window();
        for said in [
            "\"heading\":\"About Naughty Keyboard\"",
            "{\"label\":\"Version\",\"value\":\"",
            "{\"label\":\"Source code\",\"value\":\"github.com/donislawdev/Naughty-Keyboard\"}",
            "\"copyright\":\"Copyright \u{a9} 2026 DonislawDev\"",
            "\"licence\":\"The licence's full text is in the LICENSE file",
            "\"closeAction\":\"Close the About window\"",
        ] {
            assert!(window.contains(said), "{said} is not in {window}");
        }
    }

    #[test]
    fn a_page_that_did_not_open_is_named_so_the_tester_can_type_it() {
        let failed = page_failed(Session::default(), "support");
        assert_eq!(
            failed.said,
            [crate::model::Said::plain(
                "The browser did not open. The page is donislawdev.com/support.".to_owned()
            )]
        );
        assert_eq!(
            page_failed(Session::default(), "elsewhere"),
            Session::default()
        );
    }
}
