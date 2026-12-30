//! What the program says of itself: the facts and the copyright, which the
//! settings of the main window show under About (the owner's point 4 of
//! 2026-10-10).
//!
//! They come from the package manifest - the version, the author, the licence,
//! the two addresses, read by `nkb_adapters::about`, which the browser
//! extension's window reads too - and from the build, which says the year the
//! copyright names (`crates/nkb-cli/file_details.rs`). The same build puts the
//! same words into the file's details, and `tests/file_details.rs` holds
//! [`facts`] and [`copyright`] to what the built `nkb-gui.exe` carries.

use nkb_adapters::i18n;

pub use nkb_adapters::about::{facts, shown_address};

/// The copyright line: the year the build names and the author.
#[must_use]
pub fn copyright() -> String {
    i18n::about_copyright(env!("NKB_FIRST_YEAR"), &nkb_adapters::about::author())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The facts are `nkb_adapters::about`'s, tested there. The year is this
    /// program's, from its build.
    #[test]
    fn the_copyright_names_the_year_of_the_build_and_the_author() {
        assert_eq!(copyright(), "Copyright \u{a9} 2026 DonislawDev");
    }
}
