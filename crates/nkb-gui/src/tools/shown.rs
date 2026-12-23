//! The answers of `tool_text` and `tool_view` as the view takes them: the
//! structs and models of `tools.slint`, and every word that does not change
//! while the window is open. Out of `tools.rs`, so the window keeps to moving
//! answers onto the view (`D113`, the size of a file).

use nkb_adapters::i18n::{self, PacksLabel, ToolsLabel};
use nkb_adapters::tool_text::ToolText;
use nkb_adapters::tool_view::{FactLine, ListRow, columns};
use nkb_app::Tool;
use nkb_core::preview::PREVIEW_LIMIT;
use slint::{ModelRc, VecModel};

use crate::{BoxText, BoxWords, CharacterRow, Fact, HintRow, PickRow, ToolsWindow};

/// A count as the view takes it.
pub(super) fn count(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// A box as the view draws it.
pub(super) fn box_text(text: &ToolText) -> BoxText {
    let (shown, total) = text.shown();
    BoxText {
        shown: shown.into(),
        empty: text.is_empty(),
        note: total
            .map(|total| i18n::preview_elided(PREVIEW_LIMIT, total))
            .unwrap_or_default()
            .into(),
    }
}

pub(super) fn facts(lines: Vec<FactLine>) -> ModelRc<Fact> {
    let facts: Vec<Fact> = lines
        .into_iter()
        .map(|line| Fact {
            label: line.label.into(),
            value: line.value.into(),
        })
        .collect();
    ModelRc::new(VecModel::from(facts))
}

pub(super) fn character_row(row: &ListRow) -> CharacterRow {
    CharacterRow {
        lead: row.lead.as_str().into(),
        shown: row.shown.as_str().into(),
        invisible: row.invisible,
        code_point: row.code_point.as_str().into(),
        name: row.name.as_str().into(),
        category: row.category.as_str().into(),
        utf8: row.utf8.as_str().into(),
        broken: row.broken,
        heading: row.heading,
    }
}

pub(super) fn list(rows: &[ListRow]) -> ModelRc<CharacterRow> {
    ModelRc::new(VecModel::from(
        rows.iter().map(character_row).collect::<Vec<_>>(),
    ))
}

/// The keys of the footer: the comparison's Tab too. The paste key is not
/// among them - every empty box names it, and a line less is a row more of
/// the list at the window's least height.
pub(super) fn hints(tool: Tool) -> ModelRc<HintRow> {
    let tools = i18n::tools_label;
    let packs = i18n::packs_label;
    let mut rows = vec![
        (tools(ToolsLabel::KeyNextTool), tools(ToolsLabel::NextTool)),
        (packs(PacksLabel::KeyArrows), tools(ToolsLabel::ScrollList)),
        (packs(PacksLabel::KeyEscape), packs(PacksLabel::Close)),
    ];
    if tool == Tool::Compare {
        rows.insert(0, (tools(ToolsLabel::KeyTab), tools(ToolsLabel::OtherBox)));
    }
    let rows: Vec<HintRow> = rows
        .into_iter()
        .map(|(key, action)| HintRow {
            key: key.into(),
            action: action.into(),
        })
        .collect();
    ModelRc::new(VecModel::from(rows))
}

/// Every word that does not change while the window is open.
pub(super) fn label(window: &ToolsWindow) {
    let tools = i18n::tools_label;
    window.set_window_title(tools(ToolsLabel::Title).into());
    window.set_heading(tools(ToolsLabel::Heading).into());
    let rail: Vec<PickRow> = Tool::ALL
        .into_iter()
        .map(|tool| {
            let (title, detail) = i18n::tool_words(tool);
            PickRow {
                title: title.into(),
                detail: detail.into(),
                enabled: true,
                detail_wraps: true,
                ..PickRow::default()
            }
        })
        .collect();
    window.set_tools(ModelRc::new(VecModel::from(rail)));
    window.set_inspect_columns(character_row(&columns(ToolsLabel::ColumnGrapheme)));
    window.set_compare_columns(character_row(&columns(ToolsLabel::ColumnText)));
    let words = |label: ToolsLabel| BoxWords {
        label: tools(label).into(),
        placeholder: i18n::box_placeholder().into(),
        paste: tools(ToolsLabel::Paste).into(),
        clear: tools(ToolsLabel::Clear).into(),
    };
    window.set_inspect_words(words(ToolsLabel::TextBox));
    window.set_first_words(words(ToolsLabel::FirstBox));
    window.set_second_words(words(ToolsLabel::SecondBox));
    window.set_inspect_empty(i18n::inspect_empty().into());
}
