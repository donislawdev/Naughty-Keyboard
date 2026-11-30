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
use nkb_adapters::i18n::shape_line;
use nkb_core::character::{Category, Unnamed};
use nkb_core::inspect::{Described, Item, Row, Summary, rows, summary};
use nkb_core::preview::ShapeFact;
use nkb_core::text::LiteralText;

/// The schema of the JSON document. Its own axis: it says nothing about the
/// schema of `nkb lint`, `nkb emit` or `nkb boundary`.
const SCHEMA: i64 = 1;

/// Drawn in front of a mark shown alone, as the code charts of the standard
/// draw it, so the mark has something to sit on: U+25CC DOTTED CIRCLE.
const MARK_BASE: char = '\u{25CC}';

/// The version of the standard the names and categories come from.
fn unicode() -> String {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    format!("{major}.{minor}.{patch}")
}

/// The cells of one row of the table, in the order of [`columns`].
struct Cells {
    grapheme: String,
    shown: String,
    code_point: String,
    category: String,
    utf8: String,
    utf16: String,
    name: String,
}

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

/// A character as a pack file would write it when it stands alone. Anything a
/// reader would not see, or a terminal would act on, comes out escaped.
fn escaped(character: char) -> String {
    LiteralText::new(character.to_string()).escape().to_string()
}

/// A character as the table shows it: escaped when it cannot be seen, on a
/// dotted circle when it is a mark, as itself otherwise.
fn shown(character: char, category: Category) -> String {
    let written = escaped(character);
    if written != character.to_string() {
        written
    } else if category.is_mark() {
        format!("{MARK_BASE}{character}")
    } else {
        written
    }
}

fn hex_bytes(character: char) -> String {
    let mut buffer = [0u8; 4];
    let bytes: Vec<String> = character
        .encode_utf8(&mut buffer)
        .bytes()
        .map(|byte| format!("{byte:02X}"))
        .collect();
    bytes.join(" ")
}

fn hex_units(character: char) -> String {
    let mut buffer = [0u16; 2];
    let units: Vec<String> = character
        .encode_utf16(&mut buffer)
        .iter()
        .map(|unit| format!("{unit:04X}"))
        .collect();
    units.join(" ")
}

/// The code point label of section 4.8 of the standard, `<control-000A>`.
fn label(unnamed: Unnamed, code: u32) -> String {
    format!("<{}-{code:04X}>", unnamed.label_word())
}

fn cells(row: &Row) -> Cells {
    let grapheme = row
        .grapheme
        .map_or_else(|| "-".to_owned(), |n| n.to_string());
    let dash = || "-".to_owned();
    match &row.what {
        Described::Character {
            character,
            category,
            name,
            unnamed,
            unicode_1_name,
        } => {
            let code = u32::from(*character);
            let named = match (name, unnamed) {
                (Some(name), _) => name.clone(),
                (None, Some(unnamed)) => label(*unnamed, code),
                (None, None) => dash(),
            };
            Cells {
                grapheme,
                shown: shown(*character, *category),
                code_point: format!("U+{code:04X}"),
                category: category.abbreviation().to_owned(),
                utf8: hex_bytes(*character),
                utf16: hex_units(*character),
                name: unicode_1_name.map_or(named.clone(), |old| format!("{named} {old}")),
            }
        }
        Described::BadByte(byte) => Cells {
            grapheme,
            shown: dash(),
            code_point: dash(),
            category: dash(),
            utf8: format!("{byte:02X}"),
            utf16: dash(),
            name: "(a byte that is not UTF-8)".to_owned(),
        },
        Described::LoneSurrogate(unit) => Cells {
            grapheme,
            shown: dash(),
            code_point: format!("U+{unit:04X}"),
            category: Category::Cs.abbreviation().to_owned(),
            utf8: dash(),
            utf16: format!("{unit:04X}"),
            name: format!(
                "{} (a lone surrogate)",
                label(Unnamed::Surrogate, u32::from(*unit))
            ),
        },
    }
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
    lines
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
    ]
}

fn text_or_null(value: Option<String>) -> Json {
    value.map_or(Json::Null, Json::Text)
}

/// One item as JSON. Every item has every member, `null` where it has nothing
/// to say, so a script reads one shape.
fn row_json(row: &Row) -> Json {
    let (kind, character, category, name, label_, old, utf8, utf16, code) = match &row.what {
        Described::Character {
            character,
            category,
            name,
            unnamed,
            unicode_1_name,
        } => {
            let code = u32::from(*character);
            (
                "character",
                Some(*character),
                Some(*category),
                name.clone(),
                unnamed.map(|unnamed| label(unnamed, code)),
                unicode_1_name.map(str::to_owned),
                Some(hex_bytes(*character)),
                Some(hex_units(*character)),
                Some(code),
            )
        }
        Described::BadByte(byte) => (
            "bad-byte",
            None,
            None,
            None,
            None,
            None,
            Some(format!("{byte:02X}")),
            None,
            None,
        ),
        Described::LoneSurrogate(unit) => {
            let code = u32::from(*unit);
            (
                "lone-surrogate",
                None,
                Some(Category::Cs),
                None,
                Some(label(Unnamed::Surrogate, code)),
                None,
                None,
                Some(format!("{unit:04X}")),
                Some(code),
            )
        }
    };
    Json::Object(vec![
        ("position".to_owned(), Json::count(row.position)),
        ("kind".to_owned(), Json::text(kind)),
        (
            "grapheme".to_owned(),
            row.grapheme.map_or(Json::Null, Json::count),
        ),
        (
            "code_point".to_owned(),
            text_or_null(code.map(|code| format!("U+{code:04X}"))),
        ),
        (
            "character".to_owned(),
            text_or_null(character.map(String::from)),
        ),
        ("escaped".to_owned(), text_or_null(character.map(escaped))),
        (
            "category".to_owned(),
            text_or_null(category.map(|c| c.abbreviation().to_owned())),
        ),
        ("name".to_owned(), text_or_null(name)),
        ("label".to_owned(), text_or_null(label_)),
        ("unicode_1_name".to_owned(), text_or_null(old)),
        ("utf8".to_owned(), text_or_null(utf8)),
        ("utf16".to_owned(), text_or_null(utf16)),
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
        assert_eq!(
            written(&[], true),
            "{\n  \"schema\": 1,\n  \"unicode\": \"17.0.0\",\n  \"graphemes\": 0,\n  \
             \"code_points\": 0,\n  \"utf16_units\": 0,\n  \"bytes\": 0,\n  \"bad_bytes\": 0,\n  \
             \"lone_surrogates\": 0,\n  \"shape\": [],\n  \"items\": []\n}\n"
        );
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
