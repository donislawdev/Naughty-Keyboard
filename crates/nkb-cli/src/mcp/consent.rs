//! Whether assistants may use the catalogue: `nkb mcp allow`, `nkb mcp deny` and
//! `nkb mcp status`, and the question the server asks before each call (`D226`).
//!
//! The answer is one key of the settings file, the one the Settings window of the
//! palette shows. Without a clear yes in it the answer is no: no file, no key, a file
//! that cannot be used and any other value all say that nobody agreed.
//!
//! # Why the server reads it before every call
//!
//! An app starts the server once and keeps it for days. A person who says no means
//! now, not after they find out which app to close.

use crate::exit::ExitCode;
use crate::output::outln;
use nkb_adapters::SettingsFile;
use nkb_app::keep_settings::{ChangeSaved, KeptSettings};
use nkb_app::{SaveError, SettingChange, SettingsLoad, SettingsStore as _, SettingsUnusable};
use nkb_core::text::escaped_prose;
use std::io::Write as _;

/// What a tool answers when nobody agreed. The model reads it, so it says what to
/// tell the person, and that the choice is not the model's to make.
pub(super) const NOT_ALLOWED: &str = "Nothing was read, because the person has not allowed AI \
assistants to use Naughty Keyboard. Tell them that they can allow it in the Settings window of \
Naughty Keyboard, or with the command nkb mcp allow in a terminal. The choice is theirs, so do not \
run the command for them. After that the next call works, without starting this app again.";

/// Whether the person running this process allowed assistants, asked anew each time.
pub(super) fn allowed_now() -> bool {
    allowed(&SettingsFile::for_this_user())
}

fn allowed(file: &SettingsFile) -> bool {
    matches!(file.load(), SettingsLoad::Read { settings, .. } if settings.assistants == Some(true))
}

/// What a command has to say, and on which of the two streams.
#[derive(Debug, PartialEq, Eq)]
struct Told {
    code: ExitCode,
    out: String,
    err: String,
}

impl Told {
    const fn answer(out: String) -> Self {
        Self {
            code: ExitCode::Ok,
            out,
            err: String::new(),
        }
    }

    fn say(&self) -> ExitCode {
        if !self.err.is_empty() {
            let _ = writeln!(crate::output::err(), "{}", self.err);
        }
        if !self.out.is_empty() {
            outln!("{}", self.out);
        }
        self.code
    }
}

/// `nkb mcp allow`, `nkb mcp deny` and `nkb mcp status`.
pub(super) fn command(word: &str, rest: &[String]) -> ExitCode {
    if let Some(extra) = rest.first() {
        let mut err = crate::output::err();
        let _ = writeln!(
            err,
            "nkb mcp {word}: it takes nothing more, and '{}' is a second word.",
            escaped_prose(extra)
        );
        let _ = writeln!(err, "Run 'nkb mcp --help' to see what is available.");
        return ExitCode::Usage;
    }
    let file = SettingsFile::for_this_user();
    match word {
        "status" => status(&file),
        _ => change(&file, word, word == "allow"),
    }
    .say()
}

fn status(file: &SettingsFile) -> Told {
    if allowed(file) {
        return Told::answer(String::from(
            "AI assistants: allowed\nRun 'nkb mcp deny' to stop it.",
        ));
    }
    let told = Told::answer(String::from(
        "AI assistants: not allowed\nRun 'nkb mcp allow' to let them use the built-in packs.",
    ));
    // The file is there and says nothing anybody can read, which is not the same as
    // a person who said no.
    let why = match file.load() {
        SettingsLoad::Unusable(why) => cannot_be_used(file, &why),
        SettingsLoad::Nowhere { missing } => no_place(&missing),
        SettingsLoad::Absent | SettingsLoad::Read { .. } => return told,
    };
    Told {
        err: format!("nkb mcp status: {why}"),
        ..told
    }
}

fn change(file: &SettingsFile, word: &str, allow: bool) -> Told {
    let (mut kept, _) = KeptSettings::open(file);
    let why = match kept.save_now(file, SettingChange::Assistants(allow)) {
        ChangeSaved::Saved => return Told::answer(changed(allow)),
        ChangeSaved::NotSaved(Some(SaveError::Unusable(why))) => cannot_be_used(file, &why),
        ChangeSaved::NotSaved(Some(SaveError::Unwritable)) => format!(
            "the settings could not be saved to {}. Check that the folder can be written to and the file is not read-only.",
            shown(file)
        ),
        // Nothing is saved at all in a run that could not read the settings.
        ChangeSaved::NotSaved(Some(SaveError::Nowhere) | None) => match file.load() {
            SettingsLoad::Unusable(why) => cannot_be_used(file, &why),
            SettingsLoad::Nowhere { missing } => no_place(&missing),
            SettingsLoad::Absent | SettingsLoad::Read { .. } => {
                String::from("the settings could not be read. Run the command again.")
            }
        },
    };
    let stands = if allowed(file) {
        "still allowed"
    } else {
        "still not allowed"
    };
    Told {
        code: ExitCode::IoFailed,
        out: String::new(),
        err: format!("nkb mcp {word}: {why}\nNothing was changed. AI assistants are {stands}."),
    }
}

fn changed(allow: bool) -> String {
    String::from(if allow {
        "AI assistants: allowed\n\
         They get the packs built into Naughty Keyboard, and can have a text looked at. What they\n\
         read goes to the provider of the assistant. Run 'nkb mcp config' to see how to add it to\n\
         your app, and 'nkb mcp deny' to stop it."
    } else {
        "AI assistants: not allowed\n\
         An app that is running gets nothing from its next question on."
    })
}

fn shown(file: &SettingsFile) -> String {
    file.path()
        .map(|path| escaped_prose(&path.display().to_string()))
        .unwrap_or_default()
}

fn no_place(variable: &str) -> String {
    format!(
        "there is no place for settings, because {variable} does not name a folder. Set it to a full path and run the command again."
    )
}

fn cannot_be_used(file: &SettingsFile, why: &SettingsUnusable) -> String {
    let why = match why {
        SettingsUnusable::Unreadable => String::from("it could not be read"),
        SettingsUnusable::NotUtf8 => String::from("it is not valid UTF-8"),
        SettingsUnusable::TooLarge { limit_bytes } => {
            format!("it is larger than {limit_bytes} bytes")
        }
        SettingsUnusable::NotToml { line, detail } => {
            format!("line {line} does not read ({})", escaped_prose(detail))
        }
        SettingsUnusable::SchemaNotDeclared => {
            String::from("it does not have the line schema = 1 at the top")
        }
        SettingsUnusable::SchemaTooNew { found } => {
            format!("a newer version wrote it, for schema {found}")
        }
    };
    format!(
        "the settings file {} cannot be used: {why}. Fix the file or remove it, then run the command again.",
        shown(file)
    )
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A folder of its own for a test, gone with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("nkb-consent-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).expect("a folder of the test");
            Self(folder)
        }

        fn file(&self) -> SettingsFile {
            SettingsFile::at(self.path())
        }

        fn path(&self) -> PathBuf {
            self.0.join("settings.toml")
        }

        fn holding(&self, bytes: &[u8]) -> SettingsFile {
            std::fs::write(self.path(), bytes).expect("a settings file");
            self.file()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn nobody_agreed_until_the_command_says_so_and_no_longer_after_the_other_one() {
        let folder = Folder::new("both-ways");
        let file = folder.file();
        assert!(!allowed(&file));
        assert!(status(&file).out.starts_with("AI assistants: not allowed"));
        assert!(!folder.path().exists(), "asking wrote a file");

        assert_eq!(change(&file, "allow", true).code, ExitCode::Ok);
        assert!(allowed(&file));
        assert!(status(&file).out.starts_with("AI assistants: allowed"));

        assert_eq!(change(&file, "deny", false).code, ExitCode::Ok);
        assert!(!allowed(&file));
        let text = std::fs::read_to_string(folder.path()).expect("the settings");
        assert!(text.contains("allowed = false"), "{text}");
    }

    /// Everything that is not a clear yes: each kind of file that cannot be used, and
    /// each value somebody could take for one.
    #[test]
    fn only_a_file_that_reads_and_says_true_is_a_yes() {
        let folder = Folder::new("fail-closed");
        let huge = format!(
            "schema = 1\n[assistants]\nallowed = true\n# {}",
            "x".repeat(70_000)
        );
        for (bytes, unusable) in [
            (
                &b"schema = 1\n[assistants]\nallowed = \"true\"\n"[..],
                false,
            ),
            (b"schema = 1\n[assistants]\nallowed = 1\n", false),
            (b"schema = 1\n[assistants]\nALLOWED = true\n", false),
            (b"schema = 1\nassistants = true\n", false),
            (b"schema = 1\nallowed = true\n", false),
            (b"[assistants]\nallowed = true\n", true),
            (b"schema = 2\n[assistants]\nallowed = true\n", true),
            (b"schema = 1\n[assistants]\nallowed = true\n[", true),
            (b"schema = 1\n[assistants]\nallowed = true\n# \xFF\n", true),
            (huge.as_bytes(), true),
            (b"", true),
        ] {
            let file = folder.holding(bytes);
            let shown = String::from_utf8_lossy(&bytes[..bytes.len().min(60)]);
            assert!(!allowed(&file), "{shown}");
            let told = status(&file);
            assert_eq!(told.code, ExitCode::Ok);
            assert_eq!(told.err.contains("cannot be used"), unusable, "{shown}");
            // Neither word changes a file that could not be read, and both say so.
            for (word, allow) in [("allow", true), ("deny", false)] {
                let before = std::fs::read(folder.path()).expect("the settings");
                let told = change(&file, word, allow);
                let after = std::fs::read(folder.path()).expect("the settings");
                let untouched = told.code == ExitCode::IoFailed && before == after;
                assert_eq!(untouched, unusable, "{word}: {shown}");
                assert_eq!(allowed(&file), !unusable && allow, "{word}: {shown}");
                assert_eq!(
                    told.err.contains("AI assistants are still not allowed"),
                    unusable
                );
            }
        }
        assert!(allowed(
            &folder.holding(b"schema = 1\n[assistants]\nallowed = true\n")
        ));
    }

    /// The person said no and the file does not take it: they have to hear that the
    /// assistants still get their answers.
    #[test]
    fn a_no_that_could_not_be_saved_says_that_it_is_still_a_yes() {
        let folder = Folder::new("read-only");
        let file = folder.holding(b"schema = 1\n[assistants]\nallowed = true\n");
        let mut permissions = std::fs::metadata(folder.path())
            .expect("the settings")
            .permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(folder.path(), permissions).expect("read-only");
        let told = change(&file, "deny", false);
        assert_eq!(told.code, ExitCode::IoFailed);
        assert!(told.err.contains("could not be saved to"), "{}", told.err);
        assert!(told.err.contains("are still allowed"), "{}", told.err);
        assert!(told.out.is_empty());
        #[allow(
            clippy::permissions_set_readonly_false,
            reason = "a file of this test, about to be removed"
        )]
        {
            let mut permissions = std::fs::metadata(folder.path())
                .expect("the settings")
                .permissions();
            permissions.set_readonly(false);
            let _ = std::fs::set_permissions(folder.path(), permissions);
        }
    }

    #[test]
    fn a_second_word_is_a_refusal() {
        for word in ["allow", "deny", "status"] {
            assert_eq!(command(word, &[String::from("now")]), ExitCode::Usage);
        }
    }
}
