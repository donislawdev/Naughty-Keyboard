//! The pages of the project's website the program leads to, by what each is about.
//!
//! Only their paths stand here. The address of the site, and the one call that
//! hands it to a browser, are the windows' (`nkb-gui`, `web_pages`), held there by
//! `nothing_reaches_the_network.rs`.
//!
//! # In the language of the person, where the site has the page in it
//!
//! A path is said like a sentence, so each language names its own page, and one
//! the site has no such page in repeats the English path. `tests/web_pages.rs`
//! holds every path to a page there is, or a page renamed on the site would be a
//! dead link in a program that is already on somebody's computer.

use crate::language::said;

/// A page of the website.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebPage {
    GettingStarted,
    Shortcuts,
    Palette,
    Tools,
    WriteAPack,
    Assistants,
    /// What the program cannot do, system by system.
    Limits,
    Privacy,
}

impl WebPage {
    pub const ALL: [Self; 8] = [
        Self::GettingStarted,
        Self::Shortcuts,
        Self::Palette,
        Self::Tools,
        Self::WriteAPack,
        Self::Assistants,
        Self::Limits,
        Self::Privacy,
    ];
}

fn pattern_web_page(page: WebPage) -> &'static str {
    said!(match page {
        WebPage::GettingStarted => "docs/getting-started/",
        WebPage::Shortcuts => "docs/shortcuts/",
        WebPage::Palette => "docs/palette/",
        WebPage::Tools => "docs/tools/",
        WebPage::WriteAPack => "docs/write-a-pack/",
        WebPage::Assistants => "docs/ai-assistants/",
        WebPage::Limits => "docs/limits/",
        WebPage::Privacy => "privacy/",
    })
}

/// Where the page is on the site, after its address.
#[must_use]
pub fn path_of(page: WebPage) -> &'static str {
    pattern_web_page(page)
}
