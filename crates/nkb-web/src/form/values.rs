//! Which value each field of a form gets in a check of the whole form
//! (`D221`).
//!
//! # The same form, the same values
//!
//! A tester checks a form, has it fixed and checks it again, and tells somebody
//! else which check to repeat. So nothing here is drawn by chance: the values
//! follow from the packs, the number of the check - 0 for the first one on a
//! page, one more for each "next values" - and the fields in the order of the
//! page.
//!
//! # What the field says of itself, and nothing guessed
//!
//! A field is given values by its type and by the attributes HTML has for it:
//! its limits, its `inputmode`, its `autocomplete`. Its label is not read for
//! that: a label is written in the page's language, and a guess that is wrong
//! looks like a fault of the form.
//!
//! # A field with a rule
//!
//! A field that declares a limit is asked first what it does just past it, and
//! then, check after check, by turns: a value made for its rule, a value of a
//! pack. The packs take turns too, so ten fields do not get ten values of one
//! pack, and a pack written for fields of its kind comes first in each turn.
//!
//! # Not here
//!
//! Values marked offensive go into no field of a form checked whole: the tester
//! chooses such a value and the place for it, one at a time (`product-spec.md`
//! 10). Nor does a value longer than [`LONGEST`]: a hundred fields are typed
//! into one after another, and a page that counts every character of each would
//! hold the check up for minutes.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use nkb_adapters::TomlPackFormat;
use nkb_adapters::boundary_text::EnglishBoundary;
use nkb_app::MadeSet;
use nkb_app::advance_sequence::RuleSide;
use nkb_app::browse_packs::{PackEntry, list_packs};
use nkb_app::ports::{CatalogueSource, PackOrigin};
use nkb_app::send_value::ValueFacts;
use nkb_core::boundary::{
    self, DateNotation, DateRange, FieldRule, Fill, Generator, MadeValue, Side,
};
use nkb_core::calendar::Day;
use nkb_core::pack::{Pack, PackValue, Risk};
use nkb_core::report::{Arrival, PackFolder, ReportBlock};

use crate::field::{Asked, rule_of};
use crate::imported::Packs;

/// The most code points of a value of a pack this types.
const LONGEST: usize = 1_000;

/// The most code points of a value made for a rule: past the limit is where the
/// answer is, so these may be longer.
const LONGEST_MADE: usize = 10_000;

/// The kind of field, in a pack's `fields`, that suits every field.
const ANY: &str = "any";

/// A value chosen for a field, with all the panel and the ticket say of it.
#[derive(Debug, Clone)]
pub struct Planned {
    pub text: String,
    pub facts: ValueFacts,
    pub block: ReportBlock,
    /// Which side of the field's own rule it is on, for a value made for one.
    pub side: Option<RuleSide>,
}

/// A pack the values come from.
struct Loaded {
    pack: Pack,
    warnings: usize,
    origin: PackOrigin,
}

/// The packs, on the day the check runs.
pub struct Values {
    packs: Vec<Loaded>,
    today: Day,
}

/// Where a value stands: its pack, and its place in the pack.
type Place = (usize, usize);

/// What a field is given values by: its kind and the kinds of values written
/// for it. Fields alike in both share one list and take different values of it.
type Group = (String, Vec<&'static str>);

impl Values {
    pub fn read(packs: &Packs, today: Day) -> Self {
        // What the module itself holds always lists.
        let packs = list_packs(packs.catalogue(), &TomlPackFormat)
            .map(|listing| listing.entries)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|entry| match entry {
                PackEntry::Loaded {
                    pack,
                    warnings,
                    origin,
                } => Some(Loaded {
                    pack: *pack,
                    warnings,
                    origin,
                }),
                PackEntry::Refused { .. } | PackEntry::Unreadable { .. } => None,
            })
            .collect();
        Self { packs, today }
    }

    /// The value of each of `fields` in the check number `round`, `None` for a
    /// field no value is written for.
    pub fn plan(&self, fields: &[Asked], round: usize) -> Vec<Option<Planned>> {
        let groups: Vec<Group> = fields
            .iter()
            .map(|field| (field.kind.clone(), written_for(field)))
            .collect();
        let mut pools: BTreeMap<&Group, (Vec<Place>, usize)> = BTreeMap::new();
        for group in &groups {
            pools
                .entry(group)
                .or_insert_with(|| (self.pool(group), 0))
                .1 += 1;
        }
        let mut seen: BTreeMap<&Group, usize> = BTreeMap::new();
        fields
            .iter()
            .zip(&groups)
            .map(|(field, group)| {
                let (pool, alike) = &pools[group];
                let at = seen.entry(group).or_default();
                let place = *at;
                *at += 1;
                let (alike, place) = if field.kind == "password" {
                    // A password and its repetition: two texts would make the
                    // page say they differ, and nothing about either.
                    (1, 0)
                } else {
                    (*alike, place)
                };
                self.chosen(field, pool, round, (alike, place))
            })
            .collect()
    }

    /// The value of `field`, which is the field at `place` of the `alike` that
    /// share `pool`.
    fn chosen(
        &self,
        field: &Asked,
        pool: &[Place],
        round: usize,
        (alike, place): (usize, usize),
    ) -> Option<Planned> {
        let made = made_for(field);
        let rule_values = made.as_ref().map_or(0, |made| made.order.len());
        if let Some(made) = &made
            && (round.is_multiple_of(2) || pool.is_empty())
        {
            let at = if pool.is_empty() {
                round % rule_values.max(1)
            } else {
                round / 2
            };
            if let Some(&index) = made.order.get(at) {
                return self.made(made, index);
            }
        }
        // The checks before this one that took a value made for the rule.
        let taken = round.div_ceil(2).min(rule_values);
        let at = (round - taken)
            .wrapping_mul(alike)
            .wrapping_add(place)
            .checked_rem(pool.len())?;
        let (pack, value) = pool[at];
        let loaded = &self.packs[pack];
        self.planned(
            &loaded.pack,
            &loaded.pack.values[value],
            loaded.warnings,
            match loaded.origin.source {
                CatalogueSource::BuiltIn => None,
                CatalogueSource::Team => Some(PackFolder::Team),
                CatalogueSource::Own => Some(PackFolder::Own),
            },
        )
    }

    fn made(&self, made: &Made, index: usize) -> Option<Planned> {
        let mut planned = self.planned(made.set.pack(), &made.set.pack().values[index], 0, None)?;
        planned.block.made_for = Some(made.rule);
        planned.side = made.declared.then(|| RuleSide {
            generator: Generator::of(made.rule),
            side: made.values[index].side(),
        });
        Some(planned)
    }

    fn planned(
        &self,
        pack: &Pack,
        value: &PackValue,
        warnings: usize,
        folder: Option<PackFolder>,
    ) -> Option<Planned> {
        let body = value.definition.on(self.today);
        let text = body.materialise().ok()?;
        let facts = ValueFacts::of(pack, value, &body, &text, body.metrics()?, warnings);
        let block = ReportBlock {
            folder,
            ..ReportBlock::describe(pack, value, self.today, Arrival::Whole).ok()?
        };
        Some(Planned {
            text,
            facts,
            block,
            side: None,
        })
    }

    /// The values of the packs for the fields of `group`, in the order the
    /// checks take them: a value of each pack, then the next one of each, and
    /// in each turn the packs written for such a field first. Before the rest
    /// come the values the field can hold, and last the halves of a pair: half
    /// a pair says little alone.
    fn pool(&self, group: &Group) -> Vec<Place> {
        let mut found = Vec::new();
        for (at, loaded) in self.packs.iter().enumerate() {
            let pack = &loaded.pack;
            let half = |value: &PackValue| pack.halves_of(&value.id).next().is_some();
            // Mostly pairs: a pack about two fields at once, not about one.
            let paired =
                2 * pack.values.iter().filter(|value| half(value)).count() > pack.values.len();
            let best = if paired { Suits::Also } else { Suits::First };
            let mut turns: BTreeMap<(bool, bool), usize> = BTreeMap::new();
            let going = pack.values.iter().enumerate().filter_map(|(index, value)| {
                Some((index, value, self.goes_into(group, pack, value)?))
            });
            for (index, value, (fits, suits)) in going {
                let half = half(value);
                let turn = turns.entry((!fits, half)).or_default();
                found.push(((!fits, half, *turn, suits.max(best)), (at, index)));
                *turn += 1;
            }
        }
        found.sort_unstable();
        found.into_iter().map(|(_, place)| place).collect()
    }

    /// Whether a field of `group` can hold `value` of `pack`, and how well the
    /// value suits one. Nothing where it goes into none: it is written for
    /// other fields, it is offensive or too long, or the field's picker takes
    /// only what it can hold.
    fn goes_into(
        &self,
        (kind, written): &Group,
        pack: &Pack,
        value: &PackValue,
    ) -> Option<(bool, Suits)> {
        let suits = suits(pack.fields_of(value), written)?;
        let size = value.definition.metrics()?;
        if pack.risk_of(value) != Risk::Normal || !(1..=LONGEST).contains(&size.code_points) {
            return None;
        }
        let text = value.definition.on(self.today).materialise().ok()?;
        let fits = fits(kind, &text);
        (fits || !is_set(kind)).then_some((fits, suits))
    }
}

/// How well a value for `fields` suits a field that `written` describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Suits {
    /// The field is the first one the pack names: what it is about.
    First,
    /// The pack names the field further on, or is for any field.
    Also,
}

fn suits(fields: &[String], written: &[&str]) -> Option<Suits> {
    let named = fields
        .iter()
        .position(|field| written.contains(&field.as_str()));
    match named {
        Some(0) => Some(Suits::First),
        Some(_) => Some(Suits::Also),
        None => fields
            .iter()
            .any(|field| field == ANY)
            .then_some(Suits::Also),
    }
}

/// The values made for the rule a field declares.
struct Made {
    rule: FieldRule,
    /// Whether the field declares the rule, or it is the widest a date has.
    declared: bool,
    set: MadeSet,
    values: Vec<MadeValue>,
    /// The places of those the field is given, in the order of the checks.
    order: Vec<usize>,
}

/// The values made for the rule of `field`: first those outside it, the ones a
/// field that keeps to its rule does not take, then those inside, and last
/// those the rule says nothing of. `None` for a field with no rule.
fn made_for(field: &Asked) -> Option<Made> {
    let declared = rule_of(&field.kind, |name| field.declared.of(name));
    let rule = declared.or_else(|| (field.kind == "date").then(any_date).flatten())?;
    let values = boundary::values(rule);
    let mut order: Vec<usize> = (0..values.len())
        .filter(|&at| {
            let value = &values[at];
            (1..=LONGEST_MADE).contains(&value.sizes().code_points)
                && (matches!(rule, FieldRule::Length(_)) || fits(&field.kind, &value.materialise()))
        })
        .collect();
    order.sort_by_key(|&at| {
        let side = match values[at].side() {
            Side::Refused => 0,
            Side::Accepted => 1,
            Side::Depends => 2,
        };
        // Of texts, the longest first - just past the most, then exactly the
        // most - and of one length the one that says by itself where it was
        // cut.
        let (length, numbered) = match &values[at] {
            MadeValue::Length(value) => (value.length(), value.fill() == Some(Fill::Counterstring)),
            MadeValue::Number(_) | MadeValue::Date(_) => (0, false),
        };
        (side, Reverse(length), !numbered)
    });
    Some(Made {
        rule,
        declared: declared.is_some(),
        set: MadeSet::new(rule, &EnglishBoundary),
        values,
        order,
    })
}

/// The widest range `nkb boundary` makes days for: what a date field that
/// declares none is tested with.
fn any_date() -> Option<FieldRule> {
    let (first, last) = (Day::from_civil(1, 1, 1)?, Day::from_civil(9999, 12, 31)?);
    DateRange::new(Some(first), Some(last), DateNotation::Iso)
        .ok()
        .map(FieldRule::Date)
}

/// The kinds of values, by the names packs give them (`fields`), written for
/// `field`.
fn written_for(field: &Asked) -> Vec<&'static str> {
    match field.kind.as_str() {
        "email" => return vec!["email"],
        "url" => return vec!["url"],
        "number" => return vec!["number", "integer", "money"],
        "date" => return vec!["date"],
        "time" => return vec!["time"],
        "datetime-local" => return vec!["datetime"],
        "search" => return vec!["search"],
        "password" => return vec!["password"],
        "tel" => return vec!["phone", "integer", "id-number"],
        "textarea" | "editable" => return vec!["multiline", "text"],
        _ => {}
    }
    let word = |name: &str| field.declared.of(name).unwrap_or_default().to_lowercase();
    // The last word that names a field: a section and a kind of address may
    // stand before it, and `webauthn` after it.
    if let Some(kinds) = word("autocomplete")
        .split_whitespace()
        .rev()
        .find_map(filled_with)
    {
        return kinds;
    }
    match word("inputmode").as_str() {
        "numeric" => vec!["integer", "id-number"],
        "decimal" => vec!["number", "money"],
        "tel" => vec!["phone", "integer", "id-number"],
        "email" => vec!["email"],
        "url" => vec!["url"],
        "search" => vec!["search"],
        _ => vec!["text"],
    }
}

/// What a browser fills a field in with, by the word of `autocomplete` (HTML
/// Standard, "autofill field names", read 2026-12-24) - the ones a kind of
/// value is written for.
fn filled_with(word: &str) -> Option<Vec<&'static str>> {
    Some(match word {
        "name" | "given-name" | "additional-name" | "family-name" | "nickname" | "cc-name"
        | "organization" => vec!["name"],
        "username" => vec!["username"],
        "new-password" | "current-password" => vec!["password"],
        "email" => vec!["email"],
        "url" => vec!["url"],
        "street-address" | "address-line1" | "address-line2" | "address-line3"
        | "address-level1" | "address-level2" | "address-level3" | "address-level4" => {
            vec!["address"]
        }
        "postal-code" => vec!["postal-code"],
        "country" => vec!["country-code"],
        "bday" => vec!["date"],
        "transaction-amount" => vec!["money"],
        "tel" | "tel-national" => vec!["phone", "integer", "id-number"],
        "one-time-code" | "cc-number" | "cc-csc" => vec!["integer", "id-number"],
        _ => return None,
    })
}

/// Whether a field of `kind` is set rather than typed into: the browser empties
/// it of anything but a value of its kind, before the page sees it, so another
/// text says nothing of the page.
fn is_set(kind: &str) -> bool {
    matches!(kind, "date" | "time" | "datetime-local")
}

/// Whether `text` is written the way a field of `kind` holds a value (HTML
/// Standard, "common microsyntaxes", read 2026-12-24) - and for an address,
/// whether it is meant as one.
fn fits(kind: &str, text: &str) -> bool {
    match kind {
        "number" => is_number(text),
        "date" => is_date(text),
        "time" => is_time(text),
        "datetime-local" => text
            .split_once(['T', ' '])
            .is_some_and(|(day, time)| is_date(day) && is_time(time)),
        "email" => text.contains('@'),
        "url" => text.contains("://"),
        _ => true,
    }
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// A number HTML reads: `-1.5e+10`, never `+5` or `1.`.
fn is_number(text: &str) -> bool {
    let text = text.strip_prefix('-').unwrap_or(text);
    let (number, exponent) = text
        .split_once(['e', 'E'])
        .map_or((text, None), |(number, exponent)| (number, Some(exponent)));
    let (whole, part) = number
        .split_once('.')
        .map_or((number, None), |(whole, part)| (whole, Some(part)));
    (digits(whole) || (whole.is_empty() && part.is_some()))
        && part.is_none_or(digits)
        && exponent.is_none_or(|power| digits(power.strip_prefix(['+', '-']).unwrap_or(power)))
}

/// A day HTML reads: a year of four digits or more, and a day of its calendar.
fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return false;
    };
    if year.len() < 4
        || month.len() != 2
        || day.len() != 2
        || !parts.iter().all(|part| digits(part))
    {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (year.parse::<i32>(), month.parse(), day.parse()) else {
        return false;
    };
    // The last year a browser's calendar has, and its day of the calendar.
    (1..=275_760).contains(&year) && Day::from_civil(year, month, day).is_some()
}

/// A time HTML reads: `23:59`, `23:59:59`, `23:59:59.999`.
fn is_time(text: &str) -> bool {
    let (clock, part) = text
        .split_once('.')
        .map_or((text, None), |(clock, part)| (clock, Some(part)));
    let parts: Vec<&str> = clock.split(':').collect();
    let below = |text: &str, most: u32| {
        text.len() == 2 && digits(text) && text.parse::<u32>().is_ok_and(|number| number < most)
    };
    match parts.as_slice() {
        [hour, minute] => part.is_none() && below(hour, 24) && below(minute, 60),
        [hour, minute, second] => {
            below(hour, 24)
                && below(minute, 60)
                && below(second, 60)
                && part.is_none_or(|part| digits(part) && part.len() <= 3)
        }
        _ => false,
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests;
