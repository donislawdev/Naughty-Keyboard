//! The rows of a tool's list as a model that makes them when they are asked
//! for. The list asks for the rows a person can see and for no other, so a text
//! of any length costs what one screen of it costs.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nkb_adapters::tool_view::{self, ListRow};
use nkb_adapters::tools_page::ToolsPage;
use slint::{Model, ModelNotify, ModelTracker};

use crate::look::SignLine;

/// How many rows are made at a time: more than the tallest screen shows, so that
/// a list that is scrolled makes them once for many of its rows.
const BLOCK: usize = 128;

/// How many of them stand before the row that was asked for: a list that is
/// scrolled up asks for the row above.
const BEFORE: usize = BLOCK / 4;

/// The rows made last, and where the first of them stands in the list.
#[derive(Default)]
struct Made {
    first: usize,
    rows: Vec<SignLine>,
}

/// The rows of the list under the boxes.
pub(super) struct Signs {
    page: Rc<RefCell<ToolsPage>>,
    count: Cell<usize>,
    made: RefCell<Made>,
    notify: ModelNotify,
}

impl Signs {
    pub(super) fn of(page: Rc<RefCell<ToolsPage>>) -> Self {
        Self {
            page,
            count: Cell::new(0),
            made: RefCell::default(),
            notify: ModelNotify::default(),
        }
    }

    /// The list is another one now.
    pub(super) fn changed(&self) {
        self.count.set(self.page.borrow().row_count());
        self.made.take();
        self.notify.reset();
    }
}

impl Model for Signs {
    type Data = SignLine;

    fn row_count(&self) -> usize {
        self.count.get()
    }

    fn row_data(&self, row: usize) -> Option<SignLine> {
        if row >= self.count.get() {
            return None;
        }
        let mut made = self.made.borrow_mut();
        let here = |made: &Made| {
            row.checked_sub(made.first)
                .and_then(|at| made.rows.get(at))
                .cloned()
        };
        if let Some(line) = here(&made) {
            return Some(line);
        }
        let first = row.saturating_sub(BEFORE);
        let rows = self.page.borrow().rows(first, BLOCK);
        *made = Made {
            first,
            rows: rows.into_iter().map(sign).collect(),
        };
        here(&made)
    }

    fn model_tracker(&self) -> &dyn ModelTracker {
        &self.notify
    }
}

fn sign(row: ListRow) -> SignLine {
    SignLine {
        both: tool_view::kind_and_bytes(&row).join(" \u{b7} ").into(),
        lead: row.lead.into(),
        shown: row.shown.into(),
        code: row.code_point.into(),
        name: row.name.into(),
        unseen: row.invisible,
        category: row.category.into(),
        bytes: row.utf8.into(),
        broken: row.broken,
        heading: row.heading,
    }
}

// A failed expectation in a test is a failed test.
#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use nkb_adapters::tool_text::BoxId;
    use nkb_adapters::tools_page::Kept;
    use proptest::prelude::*;

    use super::*;

    fn signs(length: usize) -> Signs {
        let mut page = ToolsPage::new(Kept::default());
        // Two items a character, so that a block may begin in the middle of one.
        let text: String = "e\u{301}".repeat(length);
        page.typed(BoxId::Inspect, &text).expect("it fits");
        let signs = Signs::of(Rc::new(RefCell::new(page)));
        signs.changed();
        signs
    }

    proptest! {
        /// Whatever order the rows are asked for in, each is the one that stands
        /// there, and there is none past the end.
        #[test]
        fn a_row_is_the_one_that_stands_there(asked in prop::collection::vec(0usize..1300, 1..30)) {
            let signs = signs(600);
            for at in asked {
                let Some(line) = signs.row_data(at) else {
                    prop_assert!(at >= 1200);
                    continue;
                };
                let (lead, code) = if at % 2 == 0 {
                    ((at / 2 + 1).to_string(), "U+0065")
                } else {
                    (String::new(), "U+0301")
                };
                prop_assert_eq!((line.lead.as_str(), line.code.as_str()), (lead.as_str(), code));
            }
        }
    }

    #[test]
    fn the_rows_are_new_once_the_text_is() {
        let signs = signs(1);
        assert_eq!(signs.row_data(0).expect("a row").code, "U+0065");
        let cleared = signs.page.borrow_mut().clear(BoxId::Inspect);
        assert!(cleared.anything());
        signs.changed();
        assert_eq!((signs.row_count(), signs.row_data(0)), (0, None));
    }
}
