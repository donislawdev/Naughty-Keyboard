//! What the pages of the main window have in common, with no window: the top of
//! a page, one move of the arrow keys, and what a key or a click changed.

/// The top of a page. The same for a pack, a generator, a tool and a setting.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Head {
    pub name: String,
    pub about: String,
    /// How many things are on the page, or empty where that says nothing.
    pub count: String,
    /// A word in a frame beside the name, or empty.
    pub mark: String,
}

/// What a key or a click changed, so that a window draws that and nothing more.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Changed {
    /// The lines of the list, or what stands in them.
    pub list: bool,
    /// The page beside the list is another one.
    pub page: bool,
    /// Something on the page is, or the arrows moved to another place.
    pub value: bool,
}

impl Changed {
    pub const NOTHING: Self = Self {
        list: false,
        page: false,
        value: false,
    };
    pub const ALL: Self = Self {
        list: true,
        page: true,
        value: true,
    };
    pub const VALUE: Self = Self {
        list: false,
        page: false,
        value: true,
    };

    /// Both changes at once.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self {
            list: self.list || other.list,
            page: self.page || other.page,
            value: self.value || other.value,
        }
    }

    #[must_use]
    pub fn anything(self) -> bool {
        self != Self::NOTHING
    }
}

/// How far Page Up and Page Down go: about what fits on a screen, less a line
/// or two to hold on to.
const PAGE: usize = 8;

/// One move of the arrow keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Up,
    Down,
    PageUp,
    PageDown,
    First,
    Last,
    /// Right: into a group, or from the list to the page.
    In,
    /// Left: back to the list, or out of a group.
    Out,
}

impl Step {
    /// Where a move from `here` ends, from 0 to `last`. The ends stay the ends:
    /// a list that jumped from one to the other would lose somebody who pressed
    /// once too often.
    #[must_use]
    pub fn from(self, here: usize, last: usize) -> usize {
        match self {
            Self::Up => here.saturating_sub(1),
            Self::PageUp => here.saturating_sub(PAGE),
            Self::Down => here.saturating_add(1).min(last),
            Self::PageDown => here.saturating_add(PAGE).min(last),
            Self::First => 0,
            Self::Last => last,
            Self::In | Self::Out => here,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn no_move_leaves_the_list(here in 0usize..50, more in 0usize..50) {
            let last = here + more;
            for step in [
                Step::Up, Step::Down, Step::PageUp, Step::PageDown,
                Step::First, Step::Last, Step::In, Step::Out,
            ] {
                prop_assert!(step.from(here, last) <= last);
            }
        }
    }
}
