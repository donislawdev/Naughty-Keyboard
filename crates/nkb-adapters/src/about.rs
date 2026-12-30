//! The facts the program lists of itself, which the palette's window and the
//! browser extension's both show (`D209`): the version, the author, the
//! licence and the two addresses.
//!
//! Read from the package manifest (`[workspace.package]`), so a release that
//! raises the version changes both windows without a line here changing. The
//! year the copyright names is the build's (`crates/nkb-cli/file_details.rs`),
//! so each program passes its own to [`i18n::about_copyright`] with
//! [`author`].

use crate::i18n::{self, AboutLabel};

/// The facts the window lists, each a label and its value, in their order.
#[must_use]
pub fn facts() -> Vec<(&'static str, String)> {
    vec![
        (
            i18n::about_label(AboutLabel::Version),
            env!("CARGO_PKG_VERSION").to_owned(),
        ),
        (i18n::about_label(AboutLabel::Author), author()),
        (
            i18n::about_label(AboutLabel::Licence),
            env!("CARGO_PKG_LICENSE").to_owned(),
        ),
        (
            i18n::about_label(AboutLabel::Website),
            shown_address(env!("CARGO_PKG_HOMEPAGE")),
        ),
        (
            i18n::about_label(AboutLabel::Source),
            shown_address(env!("CARGO_PKG_REPOSITORY")),
        ),
    ]
}

/// The manifest's authors, as one line.
#[must_use]
pub fn author() -> String {
    env!("CARGO_PKG_AUTHORS").replace(':', ", ")
}

/// An address as a tester types it: without the scheme, which a browser adds
/// by itself, and without the closing slash.
#[must_use]
pub fn shown_address(address: &str) -> String {
    let bare = address
        .strip_prefix("https://")
        .or_else(|| address.strip_prefix("http://"))
        .unwrap_or(address);
    bare.strip_suffix('/').unwrap_or(bare).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_shown_the_way_a_tester_types_it() {
        assert_eq!(
            shown_address("https://naughtykeyboard.donislawdev.com/"),
            "naughtykeyboard.donislawdev.com"
        );
        assert_eq!(
            shown_address("https://github.com/donislawdev/Naughty-Keyboard"),
            "github.com/donislawdev/Naughty-Keyboard"
        );
        assert_eq!(shown_address("http://example.test/"), "example.test");
        assert_eq!(shown_address("example.test"), "example.test");
    }

    /// The five facts the owner asked for, in their order, each with a value -
    /// an empty field in the manifest would show a label beside nothing.
    #[test]
    fn the_window_lists_the_version_the_author_the_licence_and_both_addresses() {
        let facts = facts();
        let labels: Vec<&str> = facts.iter().map(|(label, _)| *label).collect();
        assert_eq!(
            labels,
            ["Version", "Author", "Licence", "Website", "Source code"]
        );
        for (label, value) in &facts {
            assert!(!value.is_empty(), "{label} has no value");
        }
        assert_eq!(facts[0].1, env!("CARGO_PKG_VERSION"));
        assert_eq!(author(), "DonislawDev");
    }
}
