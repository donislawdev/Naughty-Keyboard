//! `nkb mcp` - the catalogue and the tools for a text, for an assistant app.
//!
//! An assistant app (Claude Code, VS Code, Codex and others) starts this command and
//! talks to it over standard input and output, in the Model Context Protocol. It
//! listens on no port, so what the README promises about the network holds here
//! word for word.
//!
//! # Off until the person says yes (`D226`)
//!
//! A tool answers only after `nkb mcp allow`, or the same choice in the Settings
//! window. What it hands over is public and nothing on the computer is at stake, but
//! an app can be told to start a server by a file that came with somebody's project,
//! and what an assistant reads goes to its provider. So a person agrees first, and
//! can take it back while the app is running (`consent.rs`).
//!
//! # What there is no yes for
//!
//! The server writes no file, sends nothing, types nothing, does not touch the
//! clipboard and opens no file an assistant names. `nkb send` types into other
//! windows, and a model does what a text it reads somewhere tells it to. The packs of
//! the team and the tester's own may be private. None of these is offered at all.
//!
//! # The parts
//!
//! `message.rs` is the protocol: every version, every error code, what a message has
//! to carry. `connection.rs` answers one message. `tools.rs` is the list of tools,
//! and a file beside it holds what each group of them does. `consent.rs` is the yes
//! and the no, and `setup.rs` prints what a person adds to their app. Nothing here
//! waits for anything but the next line, because the longest answer takes
//! milliseconds.

mod arguments;
mod catalogue;
mod connection;
mod consent;
mod limits;
mod lines;
mod log;
mod message;
mod page;
mod prompts;
mod setup;
#[cfg(test)]
mod tests;
mod texts;
mod tools;
mod written;

use crate::exit::ExitCode;
use crate::help::print_mcp_help;
use crate::output::{is_open, outln};
use catalogue::Catalogue;
use connection::Connection;
use log::Log;
use std::io::{IsTerminal as _, Write as _};
use std::time::Instant;

/// `nkb mcp` - serve the assistant app that started it.
pub(crate) fn mcp(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        None => {}
        Some("-h" | "--help") => {
            print_mcp_help();
            return ExitCode::Ok;
        }
        Some("config") => return setup::config(args.get(1..).unwrap_or_default()),
        Some(word @ ("allow" | "deny" | "status")) => {
            return consent::command(word, args.get(1..).unwrap_or_default());
        }
        Some(other) => {
            let mut err = crate::output::err();
            let _ = writeln!(
                err,
                "nkb mcp: unknown word '{}'",
                nkb_core::text::escaped_prose(other)
            );
            let _ = writeln!(err, "Run 'nkb mcp --help' to see what is available.");
            return ExitCode::Usage;
        }
    }
    if std::io::stdin().is_terminal() {
        let mut err = crate::output::err();
        let _ = writeln!(
            err,
            "nkb mcp: an assistant app starts this command and talks to it. There is nothing to type here."
        );
        let _ = writeln!(
            err,
            "Run 'nkb mcp config' to see how to add it to your app."
        );
        return ExitCode::Usage;
    }
    serve()
}

/// Answers line by line until the app closes one of the two streams.
fn serve() -> ExitCode {
    let log = Log::start();
    log.take_faults();
    let mut connection = Connection::new(Catalogue::built_in(), consent::allowed_now, |line| {
        log.say(line);
    });
    let mut input = std::io::stdin().lock();
    let mut code = ExitCode::Ok;
    while is_open() {
        match lines::next_line(&mut input) {
            Ok(Some(line)) => {
                if let Some(answer) = connection.answer(&line, Instant::now()) {
                    outln!("{answer}");
                }
            }
            Ok(None) => break,
            Err(_) => {
                log.say("standard input could not be read, so the connection ends".to_owned());
                code = ExitCode::IoFailed;
                break;
            }
        }
    }
    drop(connection);
    log.end();
    code
}
