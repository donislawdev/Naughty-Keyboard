//! What `nkb tool inspect` writes: a table a person reads, or a JSON document
//! for a script, whose shape is a public contract with a `schema` of its own
//! (`ux-spec.md` 10.4).
//!
//! Both are written piece by piece through `put`, which answers whether
//! somebody is still reading: a megabyte of text is a million rows, and none
//! of them is built before the one before it is written.

use crate::english::{listed, plural};
use crate::json::Json;
use crate::sent_notes::text_counts;
use crate::tool::rows::{Cells, cells, row_json, unicode};
use nkb_adapters::i18n::shape_line;
use nkb_core::inspect::{Item, Normalized, Summary, rows, summary};
use nkb_core::preview::ShapeFact;

/// The schema of the JSON document. Its own axis: it says nothing about the
/// schema of `nkb lint`, `nkb emit` or `nkb boundary`.
const SCHEMA: i64 = 1;

/// One line of the table. The name goes last because it is the only cell of
/// unbounded width, and the character before it so it stands near its number.
fn columns(cells: &Cells) -> String {
    format!(
        "{:<8}  {:<10}  {:<10}  {:<8}  {:<11}  {:<9}  {}",
        cells.grapheme,
        cells.shown,
        cells.code_point,
        cells.category,
        cells.utf8,
        cells.utf16,
        cells.name
    )
}

fn header() -> String {
    columns(&Cells {
        grapheme: "grapheme".to_owned(),
        shown: "shown".to_owned(),
        code_point: "code point".to_owned(),
        category: "category".to_owned(),
        utf8: "UTF-8".to_owned(),
        utf16: "UTF-16".to_owned(),
        name: "name".to_owned(),
    })
}

/// The lines above the table.
fn summary_lines(counted: &Summary, empty: bool) -> Vec<String> {
    let mut lines = vec![format!("Names and categories from Unicode {}.", unicode())];
    if empty {
        lines.push("The text is empty.".to_owned());
        return lines;
    }
    lines.push(text_counts(
        counted.graphemes,
        counted.code_points,
        counted.bytes,
        counted.utf16_units,
    ));
    let mut apart = Vec::new();
    if counted.bad_bytes > 0 {
        let verb = if counted.bad_bytes == 1 { "is" } else { "are" };
        apart.push(format!(
            "{} that {verb} not UTF-8",
            plural(counted.bad_bytes, "byte")
        ));
    }
    if counted.lone_surrogates > 0 {
        apart.push(plural(counted.lone_surrogates, "lone surrogate"));
    }
    if !apart.is_empty() {
        lines.push(format!("Not counted above: {}.", listed(&apart)));
    }
    if !counted.shape.is_empty() {
        lines.push(format!("Shape: {}", shape_line(&counted.shape)));
    }
    lines.push(normalization_line(counted));
    lines
}

/// What the four normalization forms make of the text, the forms that do the
/// same thing said together: `Normalization: NFC and NFKC leave it as it is,
/// NFD and NFKD change it to 6 code points.`
fn normalization_line(counted: &Summary) -> String {
    let mut groups: Vec<(&Normalized, Vec<&str>)> = Vec::new();
    for form in &counted.normalization {
        let same = |(first, _): &&mut (&Normalized, Vec<&str>)| {
            first.changes == form.changes && first.code_points == form.code_points
        };
        match groups.iter_mut().find(same) {
            Some((_, names)) => names.push(form.form.name()),
            None => groups.push((form, vec![form.form.name()])),
        }
    }
    let phrases: Vec<String> = groups
        .iter()
        .map(|(form, names)| {
            let one = names.len() == 1;
            let who = listed(names);
            let size = plural(form.code_points, "code point");
            match (form.changes, form.code_points == counted.code_points) {
                (false, _) => format!("{who} {} it as it is", if one { "leaves" } else { "leave" }),
                (true, true) => format!(
                    "{who} {} it, still {size}",
                    if one { "changes" } else { "change" }
                ),
                (true, false) => format!(
                    "{who} {} it to {size}",
                    if one { "changes" } else { "change" }
                ),
            }
        })
        .collect();
    format!("Normalization: {}.", phrases.join(", "))
}

/// The table, through `put`.
pub(super) fn write_text(items: &[Item], mut put: impl FnMut(&str) -> bool) {
    let counted = summary(items);
    for line in summary_lines(&counted, items.is_empty()) {
        if !put(&format!("{line}\n")) {
            return;
        }
    }
    if items.is_empty() || !put(&format!("\n{}\n", header().trim_end())) {
        return;
    }
    for row in rows(items) {
        if !put(&format!("{}\n", columns(&cells(&row)).trim_end())) {
            return;
        }
    }
}

/// A shape fact by the names the website's facts give them.
fn shape_json(fact: ShapeFact) -> Json {
    let (name, count) = match fact {
        ShapeFact::ZeroWidth(n) => ("zero-width", Some(n)),
        ShapeFact::BidiControl(n) => ("bidi-control", Some(n)),
        ShapeFact::SoftHyphen(n) => ("soft-hyphen", Some(n)),
        ShapeFact::UnusualSpace(n) => ("unusual-space", Some(n)),
        ShapeFact::Tab(n) => ("tab", Some(n)),
        ShapeFact::LineBreak(n) => ("line-break", Some(n)),
        ShapeFact::OtherControl(n) => ("other-control", Some(n)),
        ShapeFact::LeadingSpace => ("leading-space", None),
        ShapeFact::TrailingSpace => ("trailing-space", None),
    };
    Json::Object(vec![
        ("fact".to_owned(), Json::text(name)),
        ("count".to_owned(), count.map_or(Json::Null, Json::count)),
    ])
}

/// What the document says before the items.
fn head(counted: &Summary) -> Vec<(String, Json)> {
    vec![
        ("schema".to_owned(), Json::Number(SCHEMA)),
        ("unicode".to_owned(), Json::text(unicode())),
        ("graphemes".to_owned(), Json::count(counted.graphemes)),
        ("code_points".to_owned(), Json::count(counted.code_points)),
        ("utf16_units".to_owned(), Json::count(counted.utf16_units)),
        ("bytes".to_owned(), Json::count(counted.bytes)),
        ("bad_bytes".to_owned(), Json::count(counted.bad_bytes)),
        (
            "lone_surrogates".to_owned(),
            Json::count(counted.lone_surrogates),
        ),
        (
            "shape".to_owned(),
            Json::Array(counted.shape.iter().copied().map(shape_json).collect()),
        ),
        (
            "normalization".to_owned(),
            Json::Array(counted.normalization.iter().map(normalized_json).collect()),
        ),
    ]
}

/// What one normalization form does, by the name the standard gives it.
fn normalized_json(form: &Normalized) -> Json {
    Json::Object(vec![
        ("form".to_owned(), Json::text(form.form.name())),
        ("changes".to_owned(), Json::Bool(form.changes)),
        ("code_points".to_owned(), Json::count(form.code_points)),
    ])
}

/// The document, through `put`.
pub(super) fn write_json(items: &[Item], mut put: impl FnMut(&str) -> bool) {
    let counted = summary(items);
    if !put(&Json::open_stream(&head(&counted), "items")) {
        return;
    }
    let mut any = false;
    for row in rows(items) {
        if !put(&row_json(&row).stream_item(!any)) {
            return;
        }
        any = true;
    }
    put(&Json::close_stream(any));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items_of_text(text: &str) -> Vec<Item> {
        text.chars().map(Item::Scalar).collect()
    }

    fn written(items: &[Item], json: bool) -> String {
        let mut out = String::new();
        let put = |piece: &str| {
            out.push_str(piece);
            true
        };
        if json {
            write_json(items, put);
        } else {
            write_text(items, put);
        }
        out
    }

    #[test]
    fn the_table_says_the_counts_then_one_line_for_each_character() {
        let text = written(&items_of_text("e\u{301}\u{3000}\n"), false);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines,
            [
                "Names and categories from Unicode 17.0.0.",
                "3 graphemes, 4 code points, 7 bytes, 4 UTF-16 units",
                "Shape: unusual space \u{D7} 1 \u{B7} line break \u{D7} 1",
                "Normalization: NFC and NFKC change it to 3 code points, NFD leaves it as it \
                 is, NFKD changes it, still 4 code points.",
                "",
                "grapheme  shown       code point  category  UTF-8        UTF-16     name",
                "1         e           U+0065      Ll        65           0065       LATIN SMALL LETTER E",
                "1         \u{25CC}\u{301}          U+0301      Mn        CC 81        0301       COMBINING ACUTE ACCENT",
                "2         \\u3000      U+3000      Zs        E3 80 80     3000       IDEOGRAPHIC SPACE",
                "3         \\u000A      U+000A      Cc        0A           000A       <control-000A> LINE FEED (LF)",
            ]
        );
    }

    #[test]
    fn broken_items_are_shown_where_they_stand_and_counted_apart() {
        let items = [
            Item::Scalar('a'),
            Item::BadByte(0xFF),
            Item::BadByte(0xFE),
            Item::LoneSurrogate(0xD800),
        ];
        let text = written(&items, false);
        assert!(
            text.contains("Not counted above: 2 bytes that are not UTF-8 and 1 lone surrogate.\n"),
            "{text}"
        );
        assert!(
            text.contains(
                "-         -           -           -         FF           -          (a byte that is not UTF-8)\n"
            ),
            "{text}"
        );
        assert!(
            text.contains(
                "U+D800      Cs        -            D800       <surrogate-D800> (a lone surrogate)"
            ),
            "{text}"
        );
    }

    #[test]
    fn an_empty_text_says_so_and_draws_no_table() {
        assert_eq!(
            written(&[], false),
            "Names and categories from Unicode 17.0.0.\nThe text is empty.\n"
        );
        let document = written(&[], true);
        assert!(
            document.starts_with(
                "{\n  \"schema\": 1,\n  \"unicode\": \"17.0.0\",\n  \"graphemes\": 0,\n  \
                 \"code_points\": 0,\n  \"utf16_units\": 0,\n  \"bytes\": 0,\n  \
                 \"bad_bytes\": 0,\n  \"lone_surrogates\": 0,\n  \"shape\": [],\n  \
                 \"normalization\": [\n    {\n      \"form\": \"NFC\",\n      \
                 \"changes\": false,\n      \"code_points\": 0\n    },\n"
            ),
            "{document}"
        );
        assert!(
            document.ends_with("    }\n  ],\n  \"items\": []\n}\n"),
            "{document}"
        );
        assert_eq!(document.matches("\"form\":").count(), 4, "{document}");
    }

    #[test]
    fn every_item_of_the_document_has_every_member() {
        let items = [
            Item::Scalar('\t'),
            Item::BadByte(0x80),
            Item::LoneSurrogate(0xDC00),
        ];
        let document = written(&items, true);
        for member in [
            "position",
            "kind",
            "grapheme",
            "code_point",
            "character",
            "escaped",
            "category",
            "name",
            "label",
            "unicode_1_name",
            "utf8",
            "utf16",
        ] {
            assert_eq!(
                document.matches(&format!("\"{member}\":")).count(),
                3,
                "{member} in {document}"
            );
        }
        assert!(document.contains("\"kind\": \"bad-byte\""));
        assert!(document.contains("\"label\": \"<surrogate-DC00>\""));
        assert!(document.contains("\"unicode_1_name\": \"CHARACTER TABULATION\""));
        assert!(
            document.contains("\"escaped\": \"\\\\u0009\""),
            "{document}"
        );
        assert!(document.contains("{\n      \"fact\": \"tab\",\n      \"count\": 1\n    }"));
    }

    #[test]
    fn a_reader_that_left_ends_the_work_at_once() {
        let items = items_of_text("abc");
        let mut pieces = 0;
        write_text(&items, |_| {
            pieces += 1;
            pieces < 2
        });
        assert_eq!(pieces, 2);
        let mut pieces = 0;
        write_json(&items, |_| {
            pieces += 1;
            false
        });
        assert_eq!(pieces, 1);
    }
}
