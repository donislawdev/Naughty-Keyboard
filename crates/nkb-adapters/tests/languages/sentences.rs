//! Every sentence the program says, read out of its source.
//!
//! The tables of sentences are Rust (`said!`, `src/language.rs`), so the source
//! is the only place that lists them all: a table is matched on a key, and
//! nothing at run time walks the keys.

use super::repo_text::source_files::rust_files;
use super::repo_text::{Lexed, Syntax, code, lex, relative, workspace_root};
use super::test_files::shipped_part;

/// The folder the tables stand in, from the root of the repository.
const SOURCE: &str = "crates/nkb-adapters/src";

/// How a table is opened.
const OPENED: &str = "said!(";

/// One module with its sentences, in the order the source has them and each
/// once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    /// Its path as Rust names it: `nkb_adapters::i18n::palette`.
    pub path: String,
    pub sentences: Vec<String>,
    /// Text in the code of the module that stands outside every table and reads
    /// like something a person would be shown.
    pub outside: Vec<String>,
}

/// Every module under `src` that has a table, by path.
pub fn modules() -> Vec<Module> {
    let source = workspace_root().join(SOURCE);
    let mut files = Vec::new();
    rust_files(&source, &mut files);
    files.sort();
    files
        .iter()
        .filter_map(|file| {
            let text = std::fs::read_to_string(file)
                .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
            let module = read(&relative(&source, file), &text);
            (!module.sentences.is_empty()).then_some(module)
        })
        .collect()
}

/// The sentences of one file, `file` being its place under `src`.
pub fn read(file: &str, text: &str) -> Module {
    let inside = file.trim_end_matches(".rs").replace('/', "::");
    let shipped = shipped_part(text);
    let lexed = lex(Syntax::Rust, shipped);
    let source: Vec<char> = shipped.chars().collect();
    let code: Vec<char> = code(shipped, &lexed).chars().collect();
    let tables = tables(&code);
    let mut module = Module {
        path: format!("nkb_adapters::{inside}"),
        sentences: Vec::new(),
        outside: Vec::new(),
    };
    for (start, literal) in literals(&source, &code, &lexed) {
        let said = tables
            .iter()
            .any(|(open, close)| (*open..*close).contains(&start));
        let list = if said {
            &mut module.sentences
        } else {
            &mut module.outside
        };
        if !list.contains(&literal) {
            list.push(literal);
        }
    }
    module.outside.retain(|text| reads_like_a_sentence(text));
    module
}

/// Where each table stands in the code: from its bracket to the one closing it.
fn tables(code: &[char]) -> Vec<(usize, usize)> {
    let opened: Vec<char> = OPENED.chars().collect();
    (0..code.len().saturating_sub(opened.len()))
        .filter(|at| code[*at..].starts_with(&opened))
        .map(|at| {
            let open = at + opened.len();
            let mut depth = 1_usize;
            let close = code[open..]
                .iter()
                .position(|character| {
                    match character {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                })
                .expect("a table is closed");
            (open, open + close)
        })
        .collect()
}

/// What stands before a literal that names a system or gives a lint its reason.
const NOT_A_TEXT: [&str; 2] = ["target_os =", "reason ="];

/// The text literals of the code, each with where it starts.
fn literals(source: &[char], code: &[char], lexed: &Lexed) -> Vec<(usize, String)> {
    lexed
        .skipped
        .iter()
        .filter(|(start, _)| source[*start] == '"')
        .filter(|(start, _)| {
            let before: String = code[start.saturating_sub(24)..*start].iter().collect();
            !NOT_A_TEXT
                .iter()
                .any(|name| before.trim_end().ends_with(name))
        })
        .map(|(start, end)| {
            let written: String = source[start + 1..end - 1].iter().collect();
            (*start, unescaped(&written))
        })
        .collect()
}

/// A literal as the program holds it.
fn unescaped(written: &str) -> String {
    let mut out = String::with_capacity(written.len());
    let mut rest = written.chars().peekable();
    while let Some(character) = rest.next() {
        if character != '\\' {
            out.push(character);
            continue;
        }
        match rest.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let point: String = rest.by_ref().skip(1).take_while(|c| *c != '}').collect();
                let point = u32::from_str_radix(&point, 16)
                    .ok()
                    .and_then(char::from_u32);
                out.push(point.expect("an escape names a character"));
            }
            // A line of the source continued on the next one.
            Some('\n') => while rest.next_if(|c| c.is_whitespace()).is_some() {},
            Some(itself) => out.push(itself),
            None => {}
        }
    }
    out
}

/// Whether a text outside the tables looks like words for a person: two words
/// with a space between them, or one that starts with a capital letter.
fn reads_like_a_sentence(text: &str) -> bool {
    let words = text
        .split(' ')
        .filter(|word| word.len() > 1 && word.chars().all(|c| c.is_ascii_alphabetic()))
        .count();
    let one_word = text.len() > 1
        && text.starts_with(|c: char| c.is_ascii_uppercase())
        && text.chars().skip(1).all(|c| c.is_ascii_lowercase());
    words > 1 || one_word
}
