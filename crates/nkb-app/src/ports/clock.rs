//! Today's date.

use nkb_core::calendar::Day;
use std::fmt;

/// Today's date in UTC, from wherever the running program gets it.
///
/// A port rather than a call to the system clock, so that a use case producing
/// dated output can be exercised against a fixed one. The core never asks for
/// the time at all: it receives the answer.
///
/// UTC rather than the machine's own zone, on purpose: a date in UTC needs no
/// time zone from the system, and `next-date` is built to land ahead of today
/// in every zone from it (`nkb_core::next_date::DAYS_AHEAD`). `Debug` so that
/// a use case holding one can say what it holds.
pub trait Clock: fmt::Debug {
    fn today(&self) -> Day;
}
