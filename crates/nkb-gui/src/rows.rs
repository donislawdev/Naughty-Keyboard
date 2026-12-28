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
        for (index, row) in rows.into_iter().enumerate() {
            if model.row_data(index).as_ref() != Some(&row) {
                model.set_row_data(index, row);
            }
        }
        return None;
    }
    Some(ModelRc::new(VecModel::from(rows)))
}
