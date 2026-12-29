//! The rows of a list on a window, changed in place.
//!
//! A model replaced whole makes every row anew, and the selected one brings
//! itself into view before the list has placed it: on a screen too short for
//! the whole list the last row stood 22 px under the list's edge, cut in half
//! (measured in the render, 2026-11-17, `shortcuts_size.rs`).

use slint::{Model, ModelRc, VecModel};

use crate::PickRow;

/// Puts `rows` into `drawn`, changing only the rows that differ: the rows the
/// list draws stay, and with them where it is scrolled to, so a press that
/// moves the selection changes no row at all. A new model for the window to
/// take only when the number of rows changed or there was none.
pub(crate) fn kept(drawn: &ModelRc<PickRow>, rows: Vec<PickRow>) -> Option<ModelRc<PickRow>> {
    if let Some(model) = drawn.as_any().downcast_ref::<VecModel<PickRow>>()
        && model.row_count() == rows.len()
    {
        put(model, rows);
        return None;
    }
    Some(ModelRc::new(VecModel::from(rows)))
}

/// Makes `model` hold `rows`, changing as few of its rows as can be: a group that
/// opens adds its lines and nothing around them is made again, so the list stays
/// where it is scrolled to.
pub(crate) fn put<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    let same = |at: usize, row: &T| model.row_data(at).as_ref() == Some(row);
    let (before, after) = (model.row_count(), rows.len());
    let short = before.min(after);
    let head = (0..short).take_while(|&at| same(at, &rows[at])).count();
    let tail = (0..short - head)
        .take_while(|&back| same(before - 1 - back, &rows[after - 1 - back]))
        .count();
    let (old, new) = (before - head - tail, after - head - tail);
    for at in (head + new..head + old).rev() {
        model.remove(at);
    }
    for (at, row) in rows.into_iter().enumerate().skip(head).take(new) {
        if at < head + old {
            model.set_row_data(at, row);
        } else {
            model.insert(at, row);
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn the_model_holds_the_rows_it_was_given(
            before in prop::collection::vec(0u8..4, 0..12),
            after in prop::collection::vec(0u8..4, 0..12),
        ) {
            let model = VecModel::from(before);
            put(&model, after.clone());
            prop_assert_eq!(model.iter().collect::<Vec<_>>(), after);
        }
    }
}
