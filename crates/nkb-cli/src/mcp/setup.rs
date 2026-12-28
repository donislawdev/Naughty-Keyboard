//! `nkb mcp config` - what to add to an assistant app so that it starts `nkb mcp`.
//!
//! The command prints and changes nothing: the settings of an app are the person's,
//! and they may hold servers of other programs. The text to add is on standard output
//! and what to do with it on standard error, so either can be read on its own.

use crate::exit::ExitCode;
use crate::json::Json;
use crate::output::outln;
use nkb_core::text::escaped_prose;
use std::io::Write as _;

/// What this program is called in the settings of every app.
const SERVER: &str = "naughty-keyboard";

/// The word after the program that starts the server.
const START: &str = "mcp";

/// The other half, for a person who has not done it: an app that is set up and gets
/// nothing looks broken.
const ALLOW_TOO: &str = "AI assistants are not allowed yet, so the app would get no answers. Run 'nkb mcp allow' too, once for all apps.";

struct App {
    /// The word a person types for it.
    id: &'static str,
    name: &'static str,
    takes: Takes,
}

/// How an app takes a server.
#[derive(Clone, Copy)]
enum Takes {
    /// A file it opens from its own settings window.
    OwnWindow,
    /// A JSON file in the home folder, with these members beside the command.
    Json(&'static str, Extra),
    /// A TOML file in the home folder.
    Toml(&'static str),
    /// A command of its own.
    Line,
    /// The two fields of a form, in an app this list does not know.
    Fields,
}

/// What an entry carries beside the command.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Extra {
    Nothing,
    /// The way the server is reached.
    Type,
    /// The same, and which of its tools the assistant may use.
    TypeAndTools,
}

/// The apps, in the order they are offered. Where each one keeps a server that starts
/// as a command was read in its own documentation on 2026-12-24. An app that reaches
/// its servers by an address, from the cloud of its maker, is not here, because this
/// program listens on none.
const APPS: [App; 9] = [
    App {
        id: "claude-desktop",
        name: "Claude Desktop",
        takes: Takes::OwnWindow,
    },
    App {
        id: "claude-code",
        name: "Claude Code",
        takes: Takes::Line,
    },
    App {
        id: "vs-code",
        name: "VS Code",
        takes: Takes::Json(".copilot/mcp-config.json", Extra::TypeAndTools),
    },
    App {
        id: "codex",
        name: "Codex",
        takes: Takes::Toml(".codex/config.toml"),
    },
    App {
        id: "gemini-cli",
        name: "Gemini CLI",
        takes: Takes::Json(".gemini/settings.json", Extra::Nothing),
    },
    App {
        id: "grok-build",
        name: "Grok Build",
        // The one file that its window and its terminal both read. The terminal keeps
        // its own in `.grok/config.toml`, which the window does not look at.
        takes: Takes::Json(".cursor/mcp.json", Extra::Type),
    },
    App {
        id: "kimi-code",
        name: "Kimi Code",
        takes: Takes::Json(".kimi-code/mcp.json", Extra::Nothing),
    },
    App {
        id: "qwen-code",
        name: "Qwen Code",
        takes: Takes::Json(".qwen/settings.json", Extra::Nothing),
    },
    App {
        id: "other",
        name: "any other app that starts its servers on this computer",
        takes: Takes::Fields,
    },
];

/// `nkb mcp config [<app>]`
pub(super) fn config(args: &[String]) -> ExitCode {
    let app = match args {
        [] => return list(),
        [word] if word == "-h" || word == "--help" => return list(),
        [word] => APPS.iter().find(|app| app.id == word),
        [_, extra, ..] => {
            return refuse(&format!(
                "one app at a time, and '{}' is a second word.",
                escaped_prose(extra)
            ));
        }
    };
    let Some(app) = app else {
        let word = args.first().map(String::as_str).unwrap_or_default();
        return refuse(&format!(
            "there is no text for an app called '{}'.",
            escaped_prose(word)
        ));
    };
    let program = std::env::current_exe().ok();
    // An app starts the server in a folder of its choosing and may not have the PATH
    // of a terminal, so the program is named by its full path.
    let Some(program) = program
        .as_deref()
        .and_then(std::path::Path::to_str)
        .filter(|path| !path.contains(char::is_control))
    else {
        let _ = writeln!(
            crate::output::err(),
            "nkb mcp config: the folder of this program has a name that settings cannot hold. Move it to another folder and try again."
        );
        return ExitCode::IoFailed;
    };
    let _ = writeln!(crate::output::err(), "{}\n", how_to(app));
    outln!("{}", text(app, program, cfg!(windows)));
    if !super::consent::allowed_now() {
        let _ = writeln!(crate::output::err(), "\n{ALLOW_TOO}");
    }
    ExitCode::Ok
}

fn refuse(sentence: &str) -> ExitCode {
    let mut err = crate::output::err();
    let _ = writeln!(err, "nkb mcp config: {sentence}");
    let _ = writeln!(err, "Run 'nkb mcp config' to see the apps there are.");
    ExitCode::Usage
}

fn list() -> ExitCode {
    outln!("'nkb mcp config <app>' prints what to add to an app. It changes nothing.\n");
    for app in &APPS {
        outln!("  {:<16} {}", app.id, app.name);
    }
    ExitCode::Ok
}

/// What a person does with the text.
fn how_to(app: &App) -> String {
    let name = app.name;
    match app.takes {
        Takes::OwnWindow => format!(
            "In {name}, open Settings, Developer, Edit Config and add this text to the file it shows. If the file already lists servers, add only the {SERVER} part to them. Then quit the app and open it again."
        ),
        Takes::Json(file, _) => format!(
            "Add this text to the file {file} in your home folder. If the file already lists servers, add only the {SERVER} part to them. Then start {name} again."
        ),
        Takes::Toml(file) => format!(
            "Add this text at the end of the file {file} in your home folder. Then start a new session of {name}."
        ),
        Takes::Line => format!(
            "Run this command in a terminal. It adds Naughty Keyboard to {name} for all your projects."
        ),
        Takes::Fields => "Give the app this command and its argument where it asks for them. The app has to run on this computer.".to_owned(),
    }
}

/// The text itself.
fn text(app: &App, program: &str, windows: bool) -> String {
    match app.takes {
        Takes::OwnWindow => json(program, Extra::Nothing),
        Takes::Json(_, extra) => json(program, extra),
        // A string of JSON is a string of TOML too: the quotes and every escape the
        // writer uses are the same in both.
        Takes::Toml(_) => format!(
            "[mcp_servers.{SERVER}]\ncommand = {}\nargs = [\"{START}\"]",
            Json::text(program).on_one_line(|_| false)
        ),
        Takes::Line => {
            // PowerShell takes two bare dashes for a mark of its own on the way into
            // a script, and npm installs `claude` as one (measured 2026-12-08).
            let end = if windows { "\"--\"" } else { "--" };
            format!(
                "claude mcp add --transport stdio --scope user {SERVER} {end} {} {START}",
                quoted(program, windows)
            )
        }
        Takes::Fields => format!("command: {program}\narguments: {START}"),
    }
}

fn json(program: &str, extra: Extra) -> String {
    let mut server = Vec::new();
    if extra != Extra::Nothing {
        server.push(("type", Json::text("stdio")));
    }
    server.push(("command", Json::text(program)));
    server.push(("args", Json::Array(vec![Json::text(START)])));
    if extra == Extra::TypeAndTools {
        server.push(("tools", Json::Array(vec![Json::text("*")])));
    }
    let servers = Json::object([(SERVER, Json::object(server))]);
    Json::object([("mcpServers", servers)])
        .render()
        .trim_end()
        .to_owned()
}

/// A path as one word of a command line. On Windows in double quotes, which both
/// PowerShell and the older command prompt take. Only a path with a character that
/// PowerShell reads inside them gets its single quotes.
fn quoted(path: &str, windows: bool) -> String {
    let plain = |character: char| {
        character.is_ascii_alphanumeric()
            || "/._-:".contains(character)
            || (windows && character == '\\')
    };
    if path.chars().all(plain) {
        path.to_owned()
    } else if !windows {
        format!("'{}'", path.replace('\'', "'\\''"))
    } else if path.contains(['$', '`', '\u{201C}', '\u{201D}', '\u{201E}']) {
        let doubled = path
            .chars()
            .flat_map(|character| {
                let quote = matches!(character, '\'' | '\u{2018}'..='\u{201B}');
                std::iter::repeat_n(character, if quote { 2 } else { 1 })
            })
            .collect::<String>();
        format!("'{doubled}'")
    } else {
        format!("\"{path}\"")
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::json::read::{Value, member, read};

    const ON_WINDOWS: &str = "C:\\Program Files\\Naughty Keyboard\\nkb.exe";
    const ELSEWHERE: &str = "/usr/local/bin/nkb";

    fn of(id: &str, program: &str, windows: bool) -> String {
        let app = APPS.iter().find(|app| app.id == id).expect("a listed app");
        text(app, program, windows)
    }

    #[test]
    fn every_app_gets_its_own_text() {
        assert_eq!(
            of("claude-code", ON_WINDOWS, true),
            "claude mcp add --transport stdio --scope user naughty-keyboard \"--\" \"C:\\Program Files\\Naughty Keyboard\\nkb.exe\" mcp"
        );
        assert_eq!(
            of("claude-code", ELSEWHERE, false),
            "claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp"
        );
        assert_eq!(
            of("codex", ON_WINDOWS, true),
            "[mcp_servers.naughty-keyboard]\ncommand = \"C:\\\\Program Files\\\\Naughty Keyboard\\\\nkb.exe\"\nargs = [\"mcp\"]"
        );
        assert_eq!(
            of("other", ELSEWHERE, false),
            "command: /usr/local/bin/nkb\narguments: mcp"
        );
    }

    #[test]
    fn every_json_text_reads_back_as_the_command_that_starts_this_program() {
        let mut read_back = Vec::new();
        for app in &APPS {
            let extra = match app.takes {
                Takes::OwnWindow => Extra::Nothing,
                Takes::Json(_, extra) => extra,
                Takes::Toml(_) | Takes::Line | Takes::Fields => continue,
            };
            let text = text(app, ON_WINDOWS, true);
            let read = read(text.as_bytes()).expect("JSON");
            let entry = [("mcpServers"), (SERVER)]
                .into_iter()
                .try_fold(&read, |value, name| member(value.as_object()?, name))
                .and_then(Value::as_object)
                .expect("an entry under the name of the server");
            let word = |name| member(entry, name).and_then(Value::as_text);
            let list = |only: &str| Value::Array(vec![Value::Text(only.to_owned())]);
            assert_eq!(word("command"), Some(ON_WINDOWS));
            assert_eq!(member(entry, "args"), Some(&list("mcp")));
            assert_eq!(
                word("type"),
                (extra != Extra::Nothing).then_some("stdio"),
                "{}",
                app.id
            );
            assert_eq!(
                member(entry, "tools"),
                (extra == Extra::TypeAndTools).then(|| list("*")).as_ref(),
                "{}",
                app.id
            );
            read_back.push(app.id);
        }
        assert_eq!(read_back.len(), 6, "{read_back:?}");
    }

    #[test]
    fn a_path_is_one_word_of_a_command_line_whatever_is_in_it() {
        for (path, windows, wanted) in [
            ("C:\\tools\\nkb.exe", true, "C:\\tools\\nkb.exe"),
            (
                "C:\\It's $here\\nkb.exe",
                true,
                "'C:\\It''s $here\\nkb.exe'",
            ),
            ("C:\\It's\\nkb.exe", true, "\"C:\\It's\\nkb.exe\""),
            ("/opt/my tools/nkb", false, "'/opt/my tools/nkb'"),
            ("/opt/it's/nkb", false, "'/opt/it'\\''s/nkb'"),
            ("/opt/a\\b/nkb", false, "'/opt/a\\b/nkb'"),
        ] {
            assert_eq!(quoted(path, windows), wanted);
        }
    }

    #[test]
    fn a_wrong_word_is_a_refusal_and_no_word_is_the_list() {
        let run = |words: &[&str]| {
            let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
            config(&words)
        };
        assert_eq!(run(&[]), ExitCode::Ok);
        assert_eq!(run(&["--help"]), ExitCode::Ok);
        assert_eq!(run(&["codex"]), ExitCode::Ok);
        assert_eq!(run(&["notepad"]), ExitCode::Usage);
        assert_eq!(run(&["codex", "vs-code"]), ExitCode::Usage);
        for app in &APPS {
            assert!(!how_to(app).is_empty());
        }
    }
}
