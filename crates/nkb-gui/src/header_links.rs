//! The links in the palette's header - GitHub, Donate, Tools, About and the
//! gear of the settings, in that order (the owner's points of
//! 2026-10-14, Tools since `D207`, the gear since `D225`) - and the pages the
//! first two open in the browser (`web_pages`).

use nkb_adapters::i18n::{self, MainLabel, PaletteLabel, ToolsLabel};
use slint::{ModelRc, SharedString, VecModel};

use crate::web_pages::{Online, opened};
use crate::{HeaderLink, HeaderLinkKind, Palette};

/// The links of the header, in the order they stand: the two that open a page
/// in the browser together, then those that open a window of the program -
/// Tools, About, and the gear beside the counter, whose words are drawn only
/// in its tip.
#[must_use]
pub fn links() -> Vec<HeaderLink> {
    [
        (
            HeaderLinkKind::SourceCode,
            i18n::label(PaletteLabel::SourceCodeLink),
        ),
        (
            HeaderLinkKind::Donate,
            i18n::label(PaletteLabel::DonateLink),
        ),
        (HeaderLinkKind::Tools, i18n::tools_label(ToolsLabel::Link)),
        (HeaderLinkKind::About, i18n::label(PaletteLabel::AboutLink)),
        (
            HeaderLinkKind::Settings,
            i18n::main_label(MainLabel::Settings),
        ),
    ]
    .into_iter()
    .map(|(kind, text)| HeaderLink {
        kind,
        text: text.into(),
    })
    .collect()
}

/// Hands the links to the palette.
pub fn show(palette: &Palette) {
    palette.set_header_links(ModelRc::new(VecModel::from(links())));
}

/// The page a link opens in the browser, or none for a link that opens a
/// window of the program.
fn page_of(link: HeaderLinkKind) -> Option<Online> {
    match link {
        HeaderLinkKind::SourceCode => Some(Online::Source),
        HeaderLinkKind::Donate => Some(Online::Support),
        HeaderLinkKind::Tools | HeaderLinkKind::About | HeaderLinkKind::Settings => None,
    }
}

/// A click on a link of the palette that opens a page. A browser that did not
/// open is said in its status line. A link that opens a window does nothing here.
pub fn open_page(palette: &Palette, link: HeaderLinkKind) {
    if let Some(Err(line)) = page_of(link).map(opened) {
        let lines = vec![SharedString::from(line)];
        palette.set_messages(ModelRc::new(VecModel::from(lines)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_link_opens_its_own_page_and_the_windows_none() {
        assert_eq!(page_of(HeaderLinkKind::SourceCode), Some(Online::Source));
        assert_eq!(page_of(HeaderLinkKind::Donate), Some(Online::Support));
        assert_eq!(page_of(HeaderLinkKind::Tools), None);
        assert_eq!(page_of(HeaderLinkKind::About), None);
        assert_eq!(page_of(HeaderLinkKind::Settings), None);
    }

    /// The order the owner chose: the two pages in the browser together, the
    /// windows of the program after them, and the gear beside the counter. Each
    /// with its own words.
    #[test]
    fn the_links_stand_github_donate_tools_about_settings() {
        let links = links();
        let kinds: Vec<HeaderLinkKind> = links.iter().map(|link| link.kind).collect();
        assert_eq!(
            kinds,
            [
                HeaderLinkKind::SourceCode,
                HeaderLinkKind::Donate,
                HeaderLinkKind::Tools,
                HeaderLinkKind::About,
                HeaderLinkKind::Settings
            ]
        );
        let words: Vec<&str> = links.iter().map(|link| link.text.as_str()).collect();
        assert_eq!(words, ["GitHub", "Donate", "Tools", "About", "Settings"]);
    }
}
