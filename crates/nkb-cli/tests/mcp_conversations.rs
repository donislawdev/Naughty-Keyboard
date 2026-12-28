//! What `nkb mcp` says to an assistant app, word for word.
//!
//! The files in `tests/mcp/` are whole conversations: a line that starts with `> ` is
//! sent to the built program, and the lines with `< ` are what it answers. The names
//! of the tools, their arguments and the texts a model reads are a contract with
//! prompts people keep, so a change of any of them shows up here as a line that
//! changed.
//!
//! Each is held after `nkb mcp allow`, with settings of its own. A file that starts
//! with the line `# assistants: not allowed` is held without it.
//!
//! After a change on purpose, write the answers again and read what is different:
//!
//! ```text
//! NKB_WRITE_MCP=1 cargo test -p nkb-cli --test mcp_conversations
//! ```
//!
//! # What it cannot see
//!
//! Whether an app understands the answers. That takes the app itself.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// What stands in a file where the version of this program is.
const VERSION: &str = "@VERSION@";

/// What a file starts with when nobody has allowed assistants in it.
const NOT_ALLOWED: &str = "# assistants: not allowed\n";

/// A person who runs `nkb`, with settings nobody else reads or writes.
struct Person(PathBuf);

impl Person {
    fn new(name: &str) -> Self {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mcp-{name}"));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder for the settings");
        Self(folder)
    }

    /// One who has allowed assistants.
    fn willing(name: &str) -> Self {
        let person = Self::new(name);
        person.says("allow");
        person
    }

    /// `nkb mcp` with these words, not started yet.
    fn nkb_mcp(&self, words: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_nkb"));
        command
            .arg("mcp")
            .args(words)
            .envs(["APPDATA", "HOME", "XDG_CONFIG_HOME"].map(|place| (place, &self.0)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// Runs `nkb mcp <word>`, and gives back what it printed.
    fn says(&self, word: &str) -> String {
        let output = self.nkb_mcp(&[word]).output().expect("nkb starts");
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        String::from_utf8(output.stdout).expect("text")
    }

    /// The server with this whole input.
    fn served(&self, input: &[u8]) -> Output {
        served(self.nkb_mcp(&[]), input)
    }
}

fn served(mut server: Command, input: &[u8]) -> Output {
    let mut server = server
        .spawn()
        .expect("the program this test run built starts");
    let mut stdin = server.stdin.take().expect("a pipe");
    let input = input.to_vec();
    // From a thread of its own, so an answer that fills its pipe cannot stop both.
    let sent = std::thread::spawn(move || stdin.write_all(&input));
    let output = server.wait_with_output().expect("the server ends");
    let _ = sent.join();
    output
}

/// The conversation with the answers the program gives today.
fn held(conversation: &str) -> String {
    let sent: Vec<&str> = conversation
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect();
    let person = if conversation.starts_with(NOT_ALLOWED) {
        Person::new("unwilling")
    } else {
        Person::willing("conversations")
    };
    let output = person.served(format!("{}\n", sent.join("\n")).as_bytes());
    assert_eq!(output.status.code(), Some(0));
    let answers = String::from_utf8(output.stdout).expect("ASCII");
    let mut answers = answers.lines().map(|answer| {
        answer.replace(
            &format!("\"version\":\"{}\"", env!("CARGO_PKG_VERSION")),
            &format!("\"version\":\"{VERSION}\""),
        )
    });
    // An answer follows what was sent, except after a line nobody answers. The file
    // says which ones those are.
    let mut told = String::new();
    let mut lines = conversation.lines().peekable();
    while let Some(line) = lines.next() {
        if line.starts_with("< ") {
            continue;
        }
        told.push_str(line);
        told.push('\n');
        if line.starts_with("> ") && lines.peek().is_some_and(|next| next.starts_with('<')) {
            told.push_str("< ");
            told.push_str(
                &answers
                    .next()
                    .expect("an answer to every line that has one"),
            );
            told.push('\n');
        }
    }
    assert_eq!(answers.next(), None, "an answer to a line that has none");
    told
}

#[test]
fn every_kept_conversation_goes_the_same_way() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/mcp");
    let mut files: Vec<PathBuf> = fs::read_dir(&folder)
        .expect("the folder of conversations")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    files.sort();
    assert!(files.len() >= 4, "{files:?}");
    for file in files {
        let kept = fs::read_to_string(&file).expect("a conversation");
        let kept = kept.replace("\r\n", "\n");
        let today = held(&kept);
        if std::env::var_os("NKB_WRITE_MCP").is_some() {
            fs::write(&file, today).expect("the conversation is written");
            continue;
        }
        for (number, (kept, today)) in kept.lines().zip(today.lines()).enumerate() {
            assert_eq!(kept, today, "{}, line {}", file.display(), number + 1);
        }
        assert_eq!(kept, today, "{}", file.display());
    }
}

/// What an app does when it is closed: the input ends, and so does the server. The
/// log names the app and each call, and nothing of what was in a call.
#[test]
fn the_server_ends_with_its_input_and_keeps_a_log_of_the_calls() {
    let output = Person::willing("log").served(
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"clientInfo\":{\"name\":\"probe\",\"version\":\"1\"}}}\n\
          {\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"inspect_text\",\"arguments\":{\"text\":\"a secret\"}}}",
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout.split(|&byte| byte == b'\n').count(), 3);
    let log = String::from_utf8(output.stderr).expect("text");
    assert_eq!(
        log,
        "nkb mcp: app: probe 1\nnkb mcp: inspect_text: answered\n"
    );
}

/// `D226`: the app starts the server once and keeps it, so a yes and a no both have
/// to reach a server that is already running, from the next call on.
#[test]
fn a_yes_and_a_no_reach_a_server_that_is_running() {
    const CALL: &[u8] = br#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"inspect_text","arguments":{"text":"a"}}}"#;
    let person = Person::new("changes-their-mind");
    let mut server = person.nkb_mcp(&[]).spawn().expect("nkb starts");
    let mut input = server.stdin.take().expect("a pipe");
    let mut output = BufReader::new(server.stdout.take().expect("a pipe"));
    let mut ask = |line: &[u8]| {
        input.write_all(line).expect("the server reads");
        input.write_all(b"\n").expect("the server reads");
        input.flush().expect("the server reads");
        let mut answer = String::new();
        output.read_line(&mut answer).expect("the server answers");
        answer
    };
    ask(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#);

    assert!(person.says("status").contains("AI assistants: not allowed"));
    assert!(ask(CALL).contains("nkb mcp allow"));
    for (word, allowed) in [("allow", true), ("deny", false), ("allow", true)] {
        person.says(word);
        let answer = ask(CALL);
        assert_eq!(!answer.contains("isError"), allowed, "{word}: {answer}");
        assert_eq!(answer.contains("characters"), allowed, "{word}: {answer}");
    }
    drop(input);
    let output = server.wait_with_output().expect("the server ends");
    let log = String::from_utf8(output.stderr).expect("text");
    assert_eq!(
        log.matches("assistants are not allowed").count(),
        2,
        "{log}"
    );
}

/// Two calls no conversation can hold: a message past the longest one, and what comes
/// after it on the same connection.
#[test]
fn a_message_past_the_limit_is_refused_and_the_next_one_answered() {
    let mut input = vec![b' '; 4 * 1024 * 1024 + 1];
    input.extend_from_slice(b"\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\n");
    let output = Person::new("too-long").served(&input);
    let answers = String::from_utf8(output.stdout).expect("ASCII");
    let answers: Vec<&str> = answers.lines().collect();
    assert!(answers[0].contains("is not read"), "{answers:?}");
    assert_eq!(answers[1..], [r#"{"jsonrpc":"2.0","id":2,"result":{}}"#]);
}
