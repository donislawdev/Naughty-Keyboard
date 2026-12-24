//! A long answer in pages. A model pays for every character it reads, and an app may
//! cut a long answer off without a word, so each stays under [`LARGEST_ANSWER`].

use super::arguments::Arguments;
use crate::json::Json;
use std::ops::Range;

/// The largest answer a tool may give, in bytes. A test holds every page of the
/// catalogue to it.
#[cfg(test)]
pub(super) const LARGEST_ANSWER: usize = 16 * 1024;

/// How many values stand on a page.
pub(super) const VALUES: usize = 20;

/// How many characters of a text, or places where two texts differ, stand on a page.
pub(super) const CHARACTERS: usize = 40;

/// One page of a list: which items are on it, and the members that say so.
pub(super) struct Page {
    pub(super) items: Range<usize>,
    pub(super) members: [(&'static str, Json); 3],
}

/// The page the arguments ask for, the first one when they do not say.
pub(super) fn page(arguments: &Arguments<'_>, total: usize, size: usize) -> Result<Page, String> {
    let pages = total.div_ceil(size).max(1);
    let page = arguments.whole("page")?.unwrap_or(1);
    if page > pages {
        return Err(if pages == 1 {
            "this answer has one page, so leave page out".to_owned()
        } else {
            format!("this answer has {pages} pages, so page must be from 1 to {pages}")
        });
    }
    let start = (page - 1) * size;
    Ok(Page {
        items: start..(start + size).min(total),
        members: [
            ("total", Json::count(total)),
            ("page", Json::count(page)),
            ("pages", Json::count(pages)),
        ],
    })
}
