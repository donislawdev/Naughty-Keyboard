//! The tools of the "Tools" window and of `nkb tool` (`D207`): which there
//! are, and in what order.
//!
//! One list for both faces (untouchable rule 12). The command line names a
//! tool by a word of its own and the window by words of the palette's
//! language, and each matches on [`Tool`] to find them, so a tool added here
//! stops both from building until each has given it its words - a tool cannot
//! be in the window and missing from `nkb tool`, or the other way round.

/// One tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// Every character of a text: code point, name, category, size (A1).
    Inspect,
    /// Two texts side by side: a verdict, then where they differ (A2).
    Compare,
}

impl Tool {
    /// Every tool, in the order the window and `nkb tool` list them.
    pub const ALL: [Self; 2] = [Self::Inspect, Self::Compare];

    /// The tool after this one in [`Self::ALL`], the first after the last.
    #[must_use]
    pub fn next(self) -> Self {
        self.step(1)
    }

    /// The tool before this one in [`Self::ALL`], the last before the first.
    #[must_use]
    pub fn previous(self) -> Self {
        self.step(Self::ALL.len() - 1)
    }

    /// Where the tool stands in [`Self::ALL`], counting from 0.
    #[must_use]
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|tool| *tool == self)
            .unwrap_or_default()
    }

    /// The tool at `index` in [`Self::ALL`], if there is one.
    #[must_use]
    pub fn at(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }

    fn step(self, by: usize) -> Self {
        Self::ALL[(self.index() + by) % Self::ALL.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_stands_once_at_its_own_index() {
        for (at, tool) in Tool::ALL.into_iter().enumerate() {
            assert_eq!(tool.index(), at);
            assert_eq!(Tool::at(at), Some(tool));
        }
        assert_eq!(Tool::at(Tool::ALL.len()), None);
    }

    #[test]
    fn next_and_previous_go_round_the_list() {
        for tool in Tool::ALL {
            assert_eq!(tool.next().previous(), tool);
            assert_ne!(tool.next(), tool, "two tools, so the next is another");
        }
        assert_eq!(Tool::Compare.next(), Tool::Inspect);
        assert_eq!(Tool::Inspect.previous(), Tool::Compare);
    }
}
