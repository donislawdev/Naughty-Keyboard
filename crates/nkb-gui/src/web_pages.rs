//! The pages the program opens in the browser: the project on GitHub, the support
//! page, and the pages of the project's website the help leads to.
//!
//! 🔴 The one place in the product that hands an address to anything. The tool
//! promises it opens no network connection, and it still does not: the
//! browser makes the connection, on a click, to one of the sites below. Nothing
//! here takes an address from a pack, a setting, a view or a file, and no function
//! here takes an address at all - a caller names a page, and the page has its
//! address. The path of a page of the website comes from the program's own tables
//! (`nkb_adapters::web_page`). The guard `nothing_reaches_the_network.rs` grants
//! `webbrowser::` to this file alone and holds the addresses in it to
//! [`SOURCE_PAGE`], [`SUPPORT_PAGE`] and [`SITE`].

use std::borrow::Cow;

use nkb_adapters::i18n;
use nkb_adapters::web_page::{WebPage, path_of};

use crate::about::shown_address;

/// The project's repository: the address the workspace manifest gives as
/// `repository` (a test holds the two together).
pub const SOURCE_PAGE: &str = "https://github.com/donislawdev/Naughty-Keyboard";

/// The page of Donate.
pub const SUPPORT_PAGE: &str = "https://donislawdev.com/support/";

/// The project's website, with the slash the path of a page follows.
pub const SITE: &str = "https://naughtykeyboard.donislawdev.com/";

/// A page the program can open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Online {
    Source,
    Support,
    Site(WebPage),
}

fn address_of(page: Online) -> Cow<'static, str> {
    match page {
        Online::Source => SOURCE_PAGE.into(),
        Online::Support => SUPPORT_PAGE.into(),
        Online::Site(page) => format!("{SITE}{}", path_of(page)).into(),
    }
}

/// Opens `page` in the browser, on the MAIN thread.
///
/// # Errors
///
/// What to say when the browser did not open: a sentence that names the page,
/// so that a person can type it. A click with no effect is never a silence
/// (untouchable rule 1).
pub(crate) fn opened(page: Online) -> Result<(), String> {
    let address = address_of(page);
    webbrowser::open(&address).map_err(|_| i18n::browser_did_not_open(&shown_address(&address)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_github_link_opens_the_repository_the_manifest_names() {
        assert_eq!(SOURCE_PAGE, env!("CARGO_PKG_REPOSITORY"));
    }

    /// Every page stands on one of the three sites, and is a page of its own.
    #[test]
    fn each_page_has_its_own_address() {
        let mut all = vec![Online::Source, Online::Support];
        all.extend(WebPage::ALL.map(Online::Site));
        let mut addresses: Vec<_> = all.iter().map(|page| address_of(*page)).collect();
        assert_eq!(addresses[0], SOURCE_PAGE);
        assert_eq!(addresses[1], SUPPORT_PAGE);
        assert!(
            addresses[2..]
                .iter()
                .all(|address| address.starts_with(SITE) && address.len() > SITE.len())
        );
        addresses.sort();
        addresses.dedup();
        assert_eq!(addresses.len(), all.len());
    }

    #[test]
    fn a_page_the_browser_did_not_open_is_named_the_way_a_tester_types_it() {
        let said = |page| i18n::browser_did_not_open(&shown_address(&address_of(page)));
        assert_eq!(
            said(Online::Source),
            "The browser did not open. The page is github.com/donislawdev/Naughty-Keyboard."
        );
        assert_eq!(
            said(Online::Support),
            "The browser did not open. The page is donislawdev.com/support."
        );
        assert_eq!(
            said(Online::Site(WebPage::Limits)),
            "The browser did not open. The page is naughtykeyboard.donislawdev.com/docs/limits."
        );
    }
}
