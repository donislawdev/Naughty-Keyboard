//! The words of the start page, which the first run of the program opens on
//! (`ux-spec.md` 5.1).
//!
//! The three steps are the first steps of the help, in the help's own words
//! where the two say the same thing ([`super::help_point`], [`super::help_press`]).

use crate::language::said;

/// The words of the start page that are nowhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartLabel {
    Title,
    /// What the program is for.
    About,
    /// The first step here, where there is a box to try it in.
    ClickAbout,
    /// The third step, for somebody who has not seen the small window yet.
    ReportAbout,
    /// Over the box, and what a screen reader calls it.
    Try,
    BoxName,
    /// Under the box, before a value came and with one in it.
    NothingYet,
    Arrived,
    /// The two ways on.
    Begin,
    Browse,
    /// What the program never does, said before the first value
    /// (`product-spec.md` 10.3).
    Promise,
}

fn pattern_start_label(label: StartLabel) -> &'static str {
    said!(match label {
        StartLabel::Title => "Welcome to Naughty Keyboard",
        StartLabel::About => {
            "It types awkward test data into any app, so you can see what breaks: very long names, invisible characters, impossible dates."
        }
        StartLabel::ClickAbout => {
            "In a browser, in a desktop app, anywhere you can type. For now, use the box below."
        }
        StartLabel::ReportAbout => {
            "A small window stays on top, shows what comes next and keeps the exact value to report."
        }
        StartLabel::Try => "Try it here",
        StartLabel::BoxName => "The box for the first try",
        StartLabel::NothingYet => "Nothing has arrived yet.",
        StartLabel::Arrived => "This value arrived. Press the same keys for the next one.",
        StartLabel::Begin => "Open the small window and start",
        StartLabel::Browse => "Browse the values first",
        StartLabel::Promise => {
            "The program does not read what other apps show, and it sends nothing over the internet."
        }
    })
}

#[must_use]
pub fn start_label(label: StartLabel) -> &'static str {
    pattern_start_label(label)
}
