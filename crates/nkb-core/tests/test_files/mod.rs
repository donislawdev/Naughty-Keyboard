//! Which source files under `src` hold nothing but tests, and where in any
//! other file its tests begin.
//!
//! A test module may stand in a file of its own, and nothing in that file says
//! so: the line above its declaration does, in another file. A guard that takes
//! such a file for the program measures tests as product code, or takes a name
//! only a test uses for a name in use. So the declarations are followed here,
//! once, for the guard on unused definitions (`hygiene.rs`), the one on file
//! sizes (`crates/nkb-adapters/tests/shape.rs`) and the one on standard output
//! (`crates/nkb-cli/tests/closed_output.rs`). The last two include this with a
//! `#[path]`, and the checks at the end run in all three.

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
        let module = module_named(line)
            .and_then(|rest| rest.strip_suffix(';'))
            .map(|module| (module, for_tests));
        if line == TESTS_ONLY {
            for_tests = true;
        } else if line.starts_with(|c: char| c.is_ascii_alphabetic()) {
            // The item the attribute stood above. What may come between the two,
            // more attributes and comments, never starts with a letter.
            for_tests = false;
        }
        module
    })
}

/// The attribute a test module stands under.
const TESTS_ONLY: &str = "#[cfg(test)]";

/// What follows `mod ` on a line that opens or declares a module, whoever may
/// see it: `mod x {`, `pub mod x;`, `pub(super) mod x {`.
fn module_named(line: &str) -> Option<&str> {
    let seen = match line.strip_prefix("pub") {
        Some(rest) if rest.starts_with('(') => rest.split_once(')')?.1.strip_prefix(' ')?,
        Some(rest) => rest.strip_prefix(' ')?,
        None => line,
    };
    seen.strip_prefix("mod ")
}

/// Where the test module of a source file begins: the index of the
/// `#[cfg(test)]` line above a module written out in the file, and of the `mod`
/// line. Attributes and comments may stand between the two, and none of them
/// starts with a letter.
///
/// A test module kept in a file of its own (`mod samples;`) may be declared
/// among the shipped modules at the top, so it begins nothing.
pub fn test_module(lines: &[&str]) -> Option<(usize, usize)> {
    lines.iter().enumerate().find_map(|(at, line)| {
        if *line != TESTS_ONLY {
            return None;
        }
        let next = lines[at + 1..]
            .iter()
            .position(|l| l.starts_with(|c: char| c.is_ascii_alphabetic()))?;
        let module = at + 1 + next;
        module_named(lines[module])
            .is_some_and(|rest| !rest.ends_with(';'))
            .then_some((at, module))
    })
}

/// Everything before the test module. This workspace keeps a file's tests at its
/// end (`shape.rs` holds it to that), so what comes before is what ships.
pub fn shipped_part(text: &str) -> &str {
    let lines: Vec<&str> = text.lines().collect();
    let Some((tests, _)) = test_module(&lines) else {
        return text;
    };
    // Inclusive of the line break, so the cut holds for `\r\n` as well.
    let shipped: usize = text.split_inclusive('\n').take(tests).map(str::len).sum();
    &text[..shipped]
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

#[test]
fn the_test_module_is_found_whoever_may_see_it_and_not_at_a_declaration() {
    for opening in [
        "mod tests {",
        "pub mod tests {",
        "pub(crate) mod tests {",
        "pub(super) mod tests {",
        "pub(in crate::words) mod tests {",
    ] {
        let inline = [
            "fn f() {}",
            TESTS_ONLY,
            "#[allow(",
            "    clippy::panic,",
            ")]",
            "// a word on it",
            opening,
            "}",
        ];
        assert_eq!(test_module(&inline), Some((1, 6)), "{opening}");
    }
    for other in ["pub(crate) mod samples;", "use std::fmt;", "fn model() {"] {
        assert_eq!(
            test_module(&[TESTS_ONLY, other, "fn f() {}"]),
            None,
            "{other}"
        );
    }
}

#[test]
fn what_ships_ends_at_the_test_module_whatever_the_line_break() {
    let shipped = "#[cfg(test)]\nmod fakes;\nmod real;\n\nfn a() {}\n\n";
    let whole = format!("{shipped}#[cfg(test)]\npub(super) mod tests {{\n}}\n");
    assert_eq!(shipped_part(&whole), shipped);
    assert_eq!(
        shipped_part(&whole.replace('\n', "\r\n")),
        shipped.replace('\n', "\r\n")
    );
    assert_eq!(shipped_part(shipped), shipped, "nothing to cut");
}
