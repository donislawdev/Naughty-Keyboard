//! The tools that read the catalogue: which packs there are, the values for a kind of
//! field, and the values some words find.

use super::arguments::Arguments;
use super::page::{VALUES, page};
use crate::browse_report::written_form;
use crate::json::Json;
use nkb_adapters::picker::search;
use nkb_adapters::{BuiltInCatalogue, SystemClock, TomlPackFormat};
use nkb_app::browse_packs::PackEntry;
use nkb_app::{Clock, list_packs};
use nkb_core::calendar::Day;
use nkb_core::pack::{Pack, PackPair, PackValue, Risk};
use nkb_core::value::{Definition, ValueBody};
use std::collections::BTreeSet;

/// The kind of field a pack names when its values suit any.
const ANY: &str = "any";

/// The longest value made by repeating that is written out, in characters.
const LONGEST_MADE: usize = 200;

/// The longest value that is written out at all. One longer than this and made of no
/// parts is named with the command that prints it.
const LONGEST_WRITTEN: usize = 2_500;

/// The packs built into this program, read once when the server starts.
pub(super) struct Catalogue {
    packs: Vec<Pack>,
    clock: Box<dyn Clock>,
}

/// A value and the pack it is of.
type Listed<'a> = (&'a Pack, &'a PackValue);

impl Catalogue {
    pub(super) fn built_in() -> Self {
        Self::with_clock(Box::new(SystemClock))
    }

    pub(super) fn with_clock(clock: Box<dyn Clock>) -> Self {
        let entries = list_packs(&BuiltInCatalogue::new(), &TomlPackFormat)
            .map_or_else(|_| Vec::new(), |listing| listing.entries);
        // Every pack that ships loads: `tests/shipped_packs.rs`.
        let packs = entries
            .into_iter()
            .filter_map(|entry| match entry {
                PackEntry::Loaded { pack, .. } => Some(*pack),
                PackEntry::Refused { .. } | PackEntry::Unreadable { .. } => None,
            })
            .collect();
        Self { packs, clock }
    }

    #[cfg(test)]
    pub(super) fn packs(&self) -> &[Pack] {
        &self.packs
    }

    pub(super) fn ids(&self) -> Vec<String> {
        self.packs.iter().map(|pack| pack.id.clone()).collect()
    }

    /// Every kind of field some value names, in the order of the alphabet.
    pub(super) fn kinds(&self) -> Vec<String> {
        let kinds: BTreeSet<&str> = self
            .values()
            .flat_map(|(pack, value)| pack.fields_of(value))
            .map(String::as_str)
            .collect();
        kinds.into_iter().map(str::to_owned).collect()
    }

    fn values(&self) -> impl Iterator<Item = Listed<'_>> {
        self.packs
            .iter()
            .flat_map(|pack| pack.values.iter().map(move |value| (pack, value)))
    }

    /// The values of one page, with the pairs they are halves of.
    fn listed(
        &self,
        values: &[Listed<'_>],
        arguments: &Arguments<'_>,
    ) -> Result<Vec<(&'static str, Json)>, String> {
        let page = page(arguments, values.len(), VALUES)?;
        let shown = values.get(page.items).unwrap_or_default();
        let today = self.clock.today();
        let mut members = Vec::from(page.members);
        members.push((
            "values",
            Json::Array(
                shown
                    .iter()
                    .map(|(pack, value)| value_json(pack, value, today))
                    .collect(),
            ),
        ));
        let halves = shown.iter().flat_map(|(pack, value)| {
            let halves = pack.halves_of(&value.id);
            halves.map(move |(pair, _)| (*pack, pair))
        });
        let mut pairs: Vec<(&Pack, &PackPair)> = Vec::new();
        for (pack, pair) in halves {
            if !pairs.iter().any(|(_, known)| std::ptr::eq(*known, pair)) {
                pairs.push((pack, pair));
            }
        }
        if !pairs.is_empty() {
            let pairs = pairs.iter().map(|(pack, pair)| pair_json(pack, pair));
            members.push(("pairs", Json::Array(pairs.collect())));
        }
        Ok(members)
    }
}

/// `list_packs`.
pub(super) fn packs(catalogue: &Catalogue, _: &Arguments<'_>) -> Result<Json, String> {
    let packs = catalogue.packs.iter().map(|pack| {
        let kinds: BTreeSet<&str> = pack
            .values
            .iter()
            .flat_map(|value| pack.fields_of(value))
            .map(String::as_str)
            .collect();
        let mut members = vec![
            ("pack", Json::text(&pack.id)),
            ("name", Json::text(&pack.name)),
            ("about", Json::text(&pack.description)),
            ("values", Json::count(pack.values.len())),
            (
                "fields",
                Json::Array(kinds.into_iter().map(Json::text).collect()),
            ),
        ];
        if pack.carries_offensive() {
            members.push(("risk", Json::text(Risk::Offensive.as_str())));
        }
        Json::object(members)
    });
    Ok(Json::object([("packs", Json::Array(packs.collect()))]))
}

/// `get_values`.
pub(super) fn values(catalogue: &Catalogue, arguments: &Arguments<'_>) -> Result<Json, String> {
    let field = arguments.text("field")?;
    let pack = arguments.text("pack")?;
    if field.is_none() && pack.is_none() {
        return Err(
            "give a field, a pack or both. list_packs says what each pack is for.".to_owned(),
        );
    }
    let known = |what: &str, given: Option<&str>, all: Vec<String>| match given {
        Some(word) if !all.iter().any(|one| one == word) => Err(format!(
            "there is no {what} \"{word}\". There are: {}.",
            all.join(", ")
        )),
        _ => Ok(()),
    };
    known("kind of field", field, catalogue.kinds())?;
    known("pack", pack, catalogue.ids())?;

    let mut found: Vec<Listed<'_>> = catalogue
        .values()
        .filter(|(of, _)| pack.is_none_or(|pack| of.id == pack))
        .collect();
    if let Some(field) = field {
        let names = |(pack, value): &Listed<'_>, kind: &str| {
            pack.fields_of(value).iter().any(|one| one == kind)
        };
        found.retain(|value| names(value, field) || names(value, ANY));
        // The values made for this kind first, and before them the ones made for few
        // others: an address that only an e-mail field can break says more about it
        // than a name with a foreign letter. The sort keeps the rest of the order.
        found.sort_by_key(|value| {
            let (pack, of) = value;
            (!names(value, field), pack.fields_of(of).len())
        });
    }
    if found.is_empty() {
        return Err(format!(
            "the pack {} has no value for a field of the kind {}. Ask for one of the two.",
            pack.unwrap_or_default(),
            field.unwrap_or_default()
        ));
    }
    let mut members = catalogue.listed(&found, arguments)?;
    if pack.is_none() {
        members.push(("from_packs", counted(&found)));
    }
    Ok(Json::object(members))
}

/// `find_values`.
pub(super) fn found(catalogue: &Catalogue, arguments: &Arguments<'_>) -> Result<Json, String> {
    let words = arguments.needed_text("words")?;
    if words.trim().is_empty() {
        return Err("words must hold a word to look for".to_owned());
    }
    let found = search(&catalogue.packs, words);
    let mut members = catalogue.listed(&found.values, arguments)?;
    members.push((
        "packs_about_it",
        Json::Array(
            found
                .packs
                .iter()
                .map(|pack| Json::text(&pack.id))
                .collect(),
        ),
    ));
    if found.values.is_empty() {
        members.push((
            "note",
            Json::text(if found.packs.is_empty() {
                "Nothing holds every one of these words. Try one word, or list_packs for what there is."
            } else {
                "No single value holds every one of these words. Ask get_values for a pack named in packs_about_it."
            }),
        ));
    }
    Ok(Json::object(members))
}

/// How many of the values are of each pack, so the next call can ask for one of them.
fn counted(values: &[Listed<'_>]) -> Json {
    let mut packs: Vec<(&str, usize)> = Vec::new();
    for (pack, _) in values {
        match packs.iter_mut().find(|(id, _)| *id == pack.id) {
            Some((_, count)) => *count += 1,
            None => packs.push((&pack.id, 1)),
        }
    }
    Json::object(packs.into_iter().map(|(id, n)| (id, Json::count(n))))
}

fn value_json(pack: &Pack, value: &PackValue, today: Day) -> Json {
    let mut members = vec![
        ("pack", Json::text(&pack.id)),
        ("id", Json::text(&value.id)),
        ("name", Json::text(&value.name)),
    ];
    members.extend(text_members(&value.definition.on(today), || {
        format!("nkb emit {}", pack.id)
    }));
    if matches!(value.definition, Definition::NextDate(_)) {
        // A test that keeps the date of today fails the day after it.
        members.push((
            "made_today_from",
            Json::text(written_form(&value.definition)),
        ));
    }
    let said = [
        ("breaks", value.breaks.as_deref()),
        ("expect", value.expect.as_deref()),
        ("source", pack.source_of(value)),
    ];
    members.extend(
        said.into_iter()
            .filter_map(|(name, text)| text.map(|text| (name, Json::text(text)))),
    );
    if pack.risk_of(value) == Risk::Offensive {
        members.push(("risk", Json::text(Risk::Offensive.as_str())));
    }
    Json::object(members)
}

fn pair_json(pack: &Pack, pair: &PackPair) -> Json {
    let mut members = vec![
        ("pack", Json::text(&pack.id)),
        ("name", Json::text(&pair.name)),
        ("first", Json::text(&pair.a)),
        ("second", Json::text(&pair.b)),
        ("relation", Json::text(&pair.relation)),
    ];
    let said = [("breaks", &pair.breaks), ("expect", &pair.expect)];
    members.extend(
        said.into_iter()
            .filter_map(|(name, text)| text.as_ref().map(|text| (name, Json::text(text)))),
    );
    Json::object(members)
}

/// The text of a value, or how to make it when it is long: a model writes
/// `"a".repeat(100000)` from two members, and a hundred thousand letters cost it more
/// than the whole conversation.
pub(super) fn text_members(
    body: &ValueBody,
    print_it: impl FnOnce() -> String,
) -> Vec<(&'static str, Json)> {
    let length = body
        .metrics()
        .map_or(usize::MAX, |metrics| metrics.code_points);
    let most = match body {
        ValueBody::Literal(_) => LONGEST_WRITTEN,
        ValueBody::Repeat { .. } | ValueBody::Padded { .. } | ValueBody::Counterstring { .. } => {
            LONGEST_MADE
        }
    };
    if length <= most
        && let Ok(text) = body.materialise()
    {
        return vec![("value", Json::Text(text))];
    }
    let part = |text: &str, times: u32| {
        Json::object([
            ("text", Json::text(text)),
            ("times", Json::Number(i64::from(times))),
        ])
    };
    let made = match body {
        ValueBody::Literal(_) => ("printed_by", Json::Text(print_it())),
        ValueBody::Repeat { unit, count } => {
            ("made_of", Json::Array(vec![part(unit.as_str(), *count)]))
        }
        ValueBody::Padded {
            padding,
            padding_count,
            unit,
            count,
        } => (
            "made_of",
            Json::Array(vec![
                part(padding.as_str(), *padding_count),
                part(unit.as_str(), *count),
            ]),
        ),
        ValueBody::Counterstring { length } => {
            ("counterstring_of", Json::Number(i64::from(*length)))
        }
    };
    vec![made, ("characters", Json::count(length))]
}
