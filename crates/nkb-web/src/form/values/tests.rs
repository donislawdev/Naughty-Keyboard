//! Which values the fields of a form get, on the packs the extension ships.

use nkb_core::boundary::date::parse_day;

use super::*;
use crate::field::{About, Declared};

fn today() -> Day {
    parse_day("2026-12-24").expect("a day")
}

fn values() -> Values {
    Values::read(&Packs::read(""), today())
}

/// A field of `kind` with the declarations `declared`.
fn field(kind: &str, declared: &[(&str, &str)]) -> Asked {
    Asked {
        kind: kind.to_owned(),
        declared: Declared::from(|name| {
            declared
                .iter()
                .find(|(declared, _)| *declared == name)
                .map(|(_, value)| (*value).to_owned())
        }),
        about: About::default(),
    }
}

fn texts(fields: &[Asked], round: usize) -> Vec<String> {
    values()
        .plan(fields, round)
        .into_iter()
        .map(|planned| planned.expect("a value").text)
        .collect()
}

/// The kinds of field a check types into.
const KINDS: [&str; 12] = [
    "text",
    "email",
    "url",
    "tel",
    "search",
    "password",
    "number",
    "textarea",
    "editable",
    "date",
    "time",
    "datetime-local",
];

#[test]
fn every_kind_of_field_has_a_value_in_every_check_and_the_same_one_each_time() {
    let fields = KINDS.map(|kind| field(kind, &[]));
    for round in [0, 1, 2, 7, 60, 5_000, usize::MAX] {
        let planned = texts(&fields, round);
        assert_eq!(planned, texts(&fields, round), "check {round}");
        assert!(planned.iter().all(|text| !text.is_empty()), "check {round}");
    }
}

#[test]
fn a_field_with_a_limit_is_asked_first_what_it_does_just_past_it() {
    let limited = [field("text", &[("maxlength", "20")])];
    let first = &values().plan(&limited, 0)[0];
    let first = first.as_ref().expect("a value");
    assert_eq!(first.text.chars().count(), 21);
    // Which side it is on is said, as it is of a value made for a rule in the
    // panel, and the ticket names the rule.
    assert_eq!(first.side.map(|side| side.side), Some(Side::Refused));
    assert!(first.block.made_for.is_some());

    // The second check asks with a value of a pack, the third with a value of
    // the rule again.
    let second = &values().plan(&limited, 1)[0];
    assert!(second.as_ref().is_some_and(|value| value.side.is_none()));
    let third = &values().plan(&limited, 2)[0];
    assert!(third.as_ref().is_some_and(|value| value.side.is_some()));
}

#[test]
fn a_number_past_its_most_and_a_day_past_its_last_come_first() {
    let number = [field(
        "number",
        &[("min", "1"), ("max", "10"), ("step", "1")],
    )];
    let text = &texts(&number, 0)[0];
    let outside: f64 = text.parse().expect("a number");
    assert!(!(1.0..=10.0).contains(&outside), "{text}");

    let day = [field(
        "date",
        &[("min", "2026-01-01"), ("max", "2026-12-31")],
    )];
    let text = &texts(&day, 0)[0];
    assert!(!text.starts_with("2026"), "{text}");
}

#[test]
fn what_is_set_rather_than_typed_gets_only_what_such_a_field_can_hold() {
    let fields = ["date", "time", "datetime-local", "number"].map(|kind| field(kind, &[]));
    let plan = values();
    for round in 0..40 {
        for (field, planned) in fields.iter().zip(plan.plan(&fields, round)) {
            let text = planned.expect("a value").text;
            assert!(
                fits(&field.kind, &text) || field.kind == "number",
                "check {round}: {} got {text:?}",
                field.kind
            );
        }
    }
    // A number field is typed into, so it is asked with other texts too, after
    // the numbers.
    assert!(fits("number", &texts(&fields, 0)[3]));
}

#[test]
fn a_date_with_no_range_says_no_side_of_a_rule_the_page_never_wrote() {
    let planned = values().plan(&[field("date", &[])], 0);
    assert!(
        planned[0]
            .as_ref()
            .is_some_and(|value| value.side.is_none())
    );
}

#[test]
fn passwords_get_one_value_and_other_fields_of_a_kind_different_ones() {
    let form = [
        field("password", &[]),
        field("text", &[]),
        field("password", &[]),
        field("text", &[]),
        field("text", &[]),
    ];
    for round in 0..5 {
        let texts = texts(&form, round);
        assert_eq!(texts[0], texts[2], "check {round}");
        assert_ne!(texts[1], texts[3], "check {round}");
        assert_ne!(texts[3], texts[4], "check {round}");
    }
}

#[test]
fn the_next_check_goes_on_where_the_last_one_ended() {
    let form = [field("text", &[]), field("text", &[])];
    let mut seen: Vec<String> = Vec::new();
    for round in 0..6 {
        seen.extend(texts(&form, round));
    }
    let count = seen.len();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), count, "a value came twice");
}

#[test]
fn an_attribute_chooses_the_values_and_a_label_never_does() {
    let mut labelled = field("text", &[]);
    "E-mail address".clone_into(&mut labelled.about.label);
    assert_eq!(texts(&[labelled], 0), texts(&[field("text", &[])], 0));

    let written = |declared| written_for(&field("text", &[declared]));
    assert_eq!(
        written(("autocomplete", "shipping postal-code")),
        ["postal-code"]
    );
    assert_eq!(written(("autocomplete", "username webauthn")), ["username"]);
    assert_eq!(written(("autocomplete", "off")), ["text"]);
    assert_eq!(written(("inputmode", "decimal")), ["number", "money"]);
    let address = &texts(&[field("text", &[("inputmode", "email")])], 0)[0];
    assert_ne!(address, &texts(&[field("text", &[])], 0)[0]);
    assert!(texts(&[field("email", &[])], 0)[0].contains('@'));
}

#[test]
fn a_pack_about_the_field_comes_first_and_every_pack_has_its_turn() {
    let values = values();
    let group = ("text".to_owned(), vec!["name"]);
    let order: Vec<&str> = values
        .pool(&group)
        .into_iter()
        .map(|(pack, _)| values.packs[pack].pack.id.as_str())
        .collect();
    assert_eq!(order[0], "names-identity");
    // One of a pack for any field comes in the first turn, before a second
    // value of the first pack.
    let of = |id: &str| order.iter().position(|pack| *pack == id).expect("a value");
    let second = order[1..].iter().position(|pack| *pack == "names-identity");
    assert!(of("whitespace") <= second.expect("a second value"));
}

#[test]
fn no_value_marked_offensive_or_too_long_is_ever_planned() {
    let values = values();
    let mut offensive = 0;
    for group in KINDS.map(|kind| (kind.to_owned(), written_for(&field(kind, &[])))) {
        for (pack, value) in values.pool(&group) {
            let pack = &values.packs[pack].pack;
            let value = &pack.values[value];
            assert_eq!(
                pack.risk_of(value),
                Risk::Normal,
                "{} {}",
                pack.id,
                value.id
            );
            let size = value.definition.metrics().expect("a size").code_points;
            assert!((1..=LONGEST).contains(&size), "{} {}", pack.id, value.id);
        }
    }
    // The packs do hold such values, or the check above would say nothing.
    for loaded in &values.packs {
        let marked = |value| loaded.pack.risk_of(value) != Risk::Normal;
        offensive += loaded
            .pack
            .values
            .iter()
            .filter(|value| marked(value))
            .count();
    }
    assert!(offensive > 0);
}

#[test]
fn a_limit_past_what_is_typed_leaves_the_field_the_packs() {
    // A thousand characters and one is made, a million is not.
    let long = [field("textarea", &[("maxlength", "1000")])];
    assert_eq!(texts(&long, 0)[0].chars().count(), 1001);
    let longer = [field("textarea", &[("maxlength", "1000000")])];
    for round in 0..4 {
        assert!(texts(&longer, round)[0].chars().count() <= LONGEST_MADE);
    }
}

#[test]
fn a_page_s_odd_attributes_plan_a_value_all_the_same() {
    let odd = [
        "",
        "-1",
        "0",
        "1",
        "abc",
        "1e9",
        "NaN",
        "99999999999999999999",
        "2026-13-45",
        "any",
        " 5 ",
        "\u{1F600}",
    ];
    for kind in KINDS {
        for text in odd {
            for other in ["", "5", "-1", "2026-01-01"] {
                let form = [field(
                    kind,
                    &[
                        ("maxlength", text),
                        ("minlength", other),
                        ("min", text),
                        ("max", other),
                        ("step", text),
                        ("autocomplete", other),
                        ("inputmode", text),
                    ],
                )];
                let values = values_once();
                for round in 0..3 {
                    assert!(
                        values.plan(&form, round)[0].is_some(),
                        "{kind} {text:?} {other:?} check {round}"
                    );
                }
            }
        }
    }
}

/// The packs read once for the test above, which asks many times.
fn values_once() -> &'static Values {
    thread_local! {
        static READ: &'static Values = Box::leak(Box::new(values()));
    }
    READ.with(|read| *read)
}

#[test]
fn numbers_days_and_times_are_read_the_way_html_reads_them() {
    for (kind, good, bad) in [
        (
            "number",
            &["0", "-1.5", ".5", "1e5", "-0", "1E-3", "-.5e+2"][..],
            &[
                "", "+5", "1.", ".", "-", "1e", "1,5", " 1", "0x10", "NaN", "1e+",
            ][..],
        ),
        (
            "date",
            &["2026-12-24", "0001-01-01", "9999-12-31", "2028-02-29"][..],
            &[
                "2026-02-29",
                "0000-01-01",
                "26-12-24",
                "2026-1-1",
                "2026-12-24T",
                "",
            ][..],
        ),
        (
            "time",
            &["00:00", "23:59:59", "23:59:59.999"][..],
            &[
                "24:00",
                "23:60",
                "23:59:60",
                "1:00",
                "23:59.5",
                "23:59:59.1234",
                "",
            ][..],
        ),
        (
            "datetime-local",
            &["2026-12-24T14:32", "2026-12-24 14:32:01"][..],
            &["2026-12-24", "2026-12-24T14:32Z", "T14:32"][..],
        ),
    ] {
        for text in good {
            assert!(fits(kind, text), "{kind} {text:?}");
        }
        for text in bad {
            assert!(!fits(kind, text), "{kind} {text:?}");
        }
    }
}
