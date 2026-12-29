//! What the page says about a pack and about one of its values, as data.

use nkb_core::character;
use nkb_core::inspect::describe;
use nkb_core::pack::{Pack, PackValue, PairHalf, Risk};
use nkb_core::preview::{KEPT_PER_END, is_invisible};
use nkb_core::text::{SHOWN_EXPLANATION, SHOWN_NAME, shown_prose};
use nkb_core::typeface::outside_guarantee;
use nkb_core::value::ValueBody;

use super::library::Stored;
use crate::character_cells::{cells, on_mark_base};
use crate::coded::{coded, has_marks, unmarked};
use crate::i18n::{self, ValuesLabel, values_count, values_label};
use crate::page::Head;
use crate::typeface::SHIPPED;

/// How many characters a keyboard does not have are listed. The rest are
/// counted, and the page says where to see them all.
const LISTED_SIGNS: usize = 6;

/// The longest value shown as people will see it. A longer one takes more than
/// a line, and its preview says enough.
const LOOKS_AT_MOST: usize = 80;

/// One value in the list of a pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueLine {
    pub name: String,
    /// What it types, on one line.
    pub preview: String,
    /// The same with marks around the codes (`coded.rs`), or empty without one.
    pub marked: String,
}

/// Everything the page says about the chosen value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Detail {
    pub name: String,
    /// Which half of a pair it is, or empty.
    pub half: String,
    /// What it types, with marks around the codes.
    pub preview: String,
    /// The part of a long value the preview leaves out, in words.
    pub left_out: String,
    /// That a character of it may have no picture where it is shown, in words.
    pub not_drawn: String,
    pub characters: String,
    pub code_points: String,
    pub bytes: String,
    pub has_unseen: bool,
    /// The value as people will see it, where its preview looks different.
    ///
    /// 🔴 The value itself, so it is drawn in a text of its own: a direction
    /// control in it turns around what stands beside it.
    pub looks: String,
    pub breaks: String,
    pub expects: String,
    /// The shortcut types this one next.
    pub next: bool,
    /// What to do to have it typed, in a sentence.
    pub how: String,
    /// Which value the shortcut types now, or empty when it is this one.
    pub next_now: String,
    /// The characters over those that are listed, in words.
    pub others: String,
}

/// One character a keyboard does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sign {
    /// The character, or empty for one nobody can see.
    pub shown: String,
    pub code: String,
    pub name: String,
    pub unseen: bool,
}

pub(super) fn head_of(stored: &Stored) -> Head {
    let mark = match &stored.pack {
        None => values_label(ValuesLabel::NotLoaded),
        Some(pack) if is_offensive(pack) => values_label(ValuesLabel::AttackText),
        Some(_) => "",
    };
    Head {
        name: stored.name.clone(),
        about: stored.about.clone(),
        count: stored.pack.as_ref().map_or_else(String::new, |pack| {
            values_count(ValuesLabel::ValueCount, pack.values.len())
        }),
        mark: mark.to_owned(),
    }
}

/// A pack is marked when it says so, or when any one of its values does.
fn is_offensive(pack: &Pack) -> bool {
    pack.risk == Risk::Offensive
        || pack
            .values
            .iter()
            .any(|value| pack.risk_of(value) == Risk::Offensive)
}

/// What a value types on one line, with its marks - and in words where there is
/// no character to draw.
fn line_of(body: &ValueBody) -> (String, Option<usize>) {
    let line = coded(body);
    if line.marked.is_empty() {
        (values_label(ValuesLabel::EmptyValue).to_owned(), None)
    } else {
        (line.marked, line.total)
    }
}

/// A value's name, safe to show: it may be a stranger's (`library.rs`).
pub(super) fn value_name(value: &PackValue) -> String {
    shown_prose(&value.name, SHOWN_NAME)
}

pub(super) fn value_line(value: &PackValue, body: &ValueBody) -> ValueLine {
    let (marked, _) = line_of(body);
    ValueLine {
        name: value_name(value),
        preview: unmarked(&marked),
        marked: if has_marks(&marked) {
            marked
        } else {
            String::new()
        },
    }
}

/// The value itself. What the shortcut types next is the page's to add.
pub(super) fn detail_of(pack: &Pack, value: &PackValue, body: &ValueBody) -> Detail {
    let (preview, total) = line_of(body);
    let metrics = body.metrics();
    let count = |count: Option<usize>| count.map_or_else(String::new, |count| count.to_string());
    let prose = |text: &Option<String>| {
        text.as_deref()
            .map_or_else(String::new, |text| shown_prose(text, SHOWN_EXPLANATION))
    };
    let halves: Vec<PairHalf> = pack.halves_of(&value.id).map(|(_, half)| half).collect();
    let signs = signs_in(body);
    Detail {
        name: value_name(value),
        half: halves
            .first()
            .map_or_else(String::new, |half| i18n::pair_half(*half).to_owned()),
        left_out: total.map_or_else(String::new, |total| i18n::left_out(KEPT_PER_END, total)),
        not_drawn: match outside_guarantee(&unmarked(&preview), &SHIPPED).len() {
            0 => String::new(),
            count => values_count(ValuesLabel::NotDrawn, count),
        },
        characters: body.graphemes().to_string(),
        code_points: count(metrics.map(|metrics| metrics.code_points)),
        bytes: count(metrics.map(|metrics| metrics.bytes)),
        has_unseen: signs.iter().any(|sign| is_invisible(*sign)),
        looks: looks_of(body, &signs),
        breaks: prose(&value.breaks),
        expects: prose(&value.expect),
        next: false,
        how: String::new(),
        next_now: String::new(),
        others: match signs.len().saturating_sub(LISTED_SIGNS) {
            0 => String::new(),
            others => values_count(ValuesLabel::OtherSigns, others),
        },
        preview,
    }
}

/// The value itself where its preview shows a code in its place - not one that
/// moves the text around, and not a long one.
fn looks_of(body: &ValueBody, signs: &[char]) -> String {
    let short = body
        .metrics()
        .is_some_and(|metrics| metrics.code_points <= LOOKS_AT_MOST);
    if !short || !signs.iter().any(|sign| is_invisible(*sign)) {
        return String::new();
    }
    match body.materialise() {
        Ok(text) if !text.chars().any(char::is_control) => text,
        _ => String::new(),
    }
}

/// The characters of a value that a usual keyboard does not have, each once, in
/// the order they stand in it.
fn signs_in(body: &ValueBody) -> Vec<char> {
    let texts: Vec<&str> = match body {
        ValueBody::Literal(text) => vec![text.as_str()],
        ValueBody::Repeat { unit, .. } => vec![unit.as_str()],
        ValueBody::Padded { padding, unit, .. } => vec![padding.as_str(), unit.as_str()],
        ValueBody::Counterstring { .. } => Vec::new(),
    };
    let mut met = std::collections::BTreeSet::new();
    texts
        .iter()
        .flat_map(|text| text.chars())
        .filter(|c| !c.is_ascii_graphic() && *c != ' ')
        .filter(|c| met.insert(*c))
        .collect()
}

pub(super) fn signs_of(body: &ValueBody) -> Vec<Sign> {
    signs_in(body)
        .into_iter()
        .take(LISTED_SIGNS)
        .map(sign)
        .collect()
}

fn sign(c: char) -> Sign {
    let unseen = is_invisible(c);
    let told = cells(&describe(c));
    Sign {
        shown: if unseen {
            String::new()
        } else {
            on_mark_base(c, character::category(c))
        },
        code: told.code_point.unwrap_or_default(),
        name: told.name,
        unseen,
    }
}
