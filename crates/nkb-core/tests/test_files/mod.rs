//! Which source files under `src` hold nothing but tests.
//!
//! A test module may stand in a file of its own, and nothing in that file says
//! so: the line above its declaration does, in another file. A guard that takes
//! such a file for the program measures tests as product code, or takes a name
//! only a test uses for a name in use. So the declarations are followed here,
//! once, for the guard on unused definitions (`hygiene.rs`) and for the one on
//! file sizes (`crates/nkb-adapters/tests/shape.rs`), which includes this with a
//! `#[path]`. The checks at the end run in both.

use std::collections::BTreeSet;

/// The files compiled for tests only, out of `files` given as (path, text): a
/// module declared under `#[cfg(test)]`, and every module such a file declares.
pub fn only_for_tests(files: &[(&str, &str)]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    loop {
        let before = found.len();
        for (file, text) in files {
            let whole = found.contains(*file);
            found.extend(
                declared_modules(text)
                    .filter(|(_, for_tests)| whole || *for_tests)
                    .map(|(module, _)| file_of_module(file, module)),
            );
        }
        if found.len() == before {
            return found;
        }
    }
}

/// The modules a file declares in files of their own (`mod name;`), each with
/// whether `#[cfg(test)]` stands above it.
fn declared_modules(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut for_tests = false;
    text.lines().filter_map(move |line| {
        let module = ["mod ", "pub mod ", "pub(crate) mod ", "pub(super) mod "]
            .iter()
            .find_map(|opening| line.strip_prefix(opening))
            .and_then(|rest| rest.strip_suffix(';'))
            .map(|module| (module, for_tests));
        if line == "#[cfg(test)]" {
            for_tests = true;
        } else if line.starts_with(|c: char| c.is_ascii_alphabetic()) {
            // The item the attribute stood above. What may come between the two,
            // more attributes and comments, never starts with a letter.
            for_tests = false;
        }
        module
    })
}

/// Where the file of `module`, declared in `file`, stands. `lib.rs` and
/// `main.rs` are the root of their directory, any other file has a directory of
/// its own name.
fn file_of_module(file: &str, module: &str) -> String {
    let (directory, name) = file.rsplit_once('/').unwrap_or(("", file));
    match name.strip_suffix(".rs") {
        Some("lib" | "main") | None => format!("{directory}/{module}.rs"),
        Some(stem) => format!("{directory}/{stem}/{module}.rs"),
    }
}

#[test]
fn a_file_is_only_for_tests_when_its_declaration_says_so() {
    let files = [
        (
            "p/src/lib.rs",
            "mod shown;\n#[cfg(test)]\npub(crate) mod fakes;\nmod after;\n",
        ),
        (
            "p/src/shown.rs",
            "#[cfg(test)]\n#[allow(\n    clippy::panic,\n)]\nmod tests;\n",
        ),
        (
            "p/src/after.rs",
            "#[cfg(test)]\nuse std::rc::Rc;\nmod kept;\n#[cfg(test)]\nmod inline {\n}\n",
        ),
        // Declared for tests itself, so what it declares is for tests too.
        ("p/src/fakes.rs", "mod samples;\n"),
    ];
    assert_eq!(
        only_for_tests(&files).into_iter().collect::<Vec<_>>(),
        [
            "p/src/fakes.rs",
            "p/src/fakes/samples.rs",
            "p/src/shown/tests.rs"
        ]
    );
}
