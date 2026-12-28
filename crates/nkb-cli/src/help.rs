//! The help of `nkb` and of each of its commands - out of `main.rs`, which
//! stands at the ceiling of `D113`. Every word here is also on the website:
//! `tests/site_facts.rs` reads each help and fails while the site says
//! something else.

use crate::VERSION;
use crate::output::outln;

/// The option every command that reads the catalogue takes (`D173`), worded
/// once. Its first line starts at the quote: a line broken after it would lose
/// the spaces it begins with.
const TEAM_FOLDER_OPTION: &str =
    "      --team-folder <folder>  Read the team's packs from this folder instead
                 of the one the settings file names. A relative path is
                 read from the current folder";

/// Where packs come from, said once for the commands that read them.
const THREE_PLACES: &str = "\
Packs come from three places: the ones built in, the team folder (from
--team-folder or the settings file) and your own folder beside the
settings file. A pack in a folder is used instead of a built-in pack of
the same name, and an own pack instead of a team pack.";

pub(crate) fn print_packs_help() {
    outln!(
        "\
nkb packs - list the packs this build can offer

Usage:
  nkb packs [--team-folder <folder>]

{THREE_PLACES}

Every run also states which pack sources were read and which were not,
because a list drawn from one source looks exactly like a complete one.

Options:
{TEAM_FOLDER_OPTION}
  -h, --help     Show this help and exit with 0"
    );
}

pub(crate) fn print_send_help() {
    outln!(
        "\
nkb send - type one value into the focused field

Usage:
  nkb send <pack> [--index N] [--delay S] [--clear] [--team-folder <folder>]
  nkb send [--max-length N] [--min-length N] [--unit U] [--content C]
           --index N [--delay S] [--clear]
  nkb send [--min-number X] [--max-number X] [--step X]
           [--decimal-separator S] --index N [--delay S] [--clear]
  nkb send [--min-date D] [--max-date D] [--date-format F]
           --index N [--delay S] [--clear]

Put one value into whatever field has the keyboard focus: a value of a
pack, or one of the values nkb boundary makes for the rule of a field.

{THREE_PLACES}

A rule takes the place of the pack: how long a text may be, which numbers
the field takes or which days. Its values are the ones nkb boundary prints
for the same options, in the same order, and --index says which one, so it
is needed. After the value the command says whether a field that keeps to
the rule should take it.

Options:
  --index N      which value, counting from 1 in the pack's own order
                 (default: 1), or in the order nkb boundary prints the
                 values of a rule (needed then). The order of values is
                 the order of testing.
  --max-length N  the most the field takes, from 1 to 100000: type a value
                 made for this limit instead of a value of a pack
  --min-length N  the least the field takes, from 1 to 100000
  --unit U       what the limit is counted in: graphemes (the default),
                 code-points, utf16 or bytes
  --content C    what the field takes: text (the default), email or url
  --min-number X  the least number the field takes, such as -5 or 0.01
  --max-number X  the most
  --step X       the step between two numbers the field takes
  --decimal-separator S  the decimal sign the value is typed with: dot
                 (the default) or comma. The numbers here take a dot
  --min-date D   the first day the field takes, written as 2026-12-31
  --max-date D   the last day, written the same way
  --date-format F  how the value is typed: iso (the default), dotted,
                 day-first or month-first
  --delay S      seconds to wait first, so you can focus the target
                 (default: 3). Use 0 when something else focuses it.
  --clear        press Home, Shift+End, Delete first, clearing the current
                 line of the field. Never selects beyond the line, so a
                 multi-line field keeps its other lines. Without this switch
                 the only keys sent are the value's own characters.
{TEAM_FOLDER_OPTION}
  -h, --help     Show this help and exit with 0

The value goes to the focused window, not to standard output.
Everything you read here is on standard error.
Nothing is sent while Ctrl, Alt, Shift or Win is held on the keyboard:
the command waits up to two seconds for them to come up, then refuses.
Nothing is sent to a window running with higher privileges than nkb,
such as an application started as administrator: the system would drop
the keystrokes without a word, so the command refuses and exits with 4.
Nothing is sent when the keyboard focus is on a button, a link, a list item
or a page that is not editable: keys there act on that control, so the
command refuses and exits with 4. Where it cannot tell, it sends.
Press Escape to stop a send in progress: nothing more is typed, the command
says how much arrived and exits with 4. Escape belongs to the command only
while it types - before and after, the key is the application's."
    );
}

pub(crate) fn print_mcp_help() {
    outln!(
        "\
nkb mcp - offer the catalogue to an AI assistant app

Usage:
  nkb mcp allow | deny | status
  nkb mcp config [<app>]
  nkb mcp

An assistant app, such as Claude Code, VS Code or Codex, starts 'nkb mcp' and
talks to it over standard input and output, in the Model Context Protocol.
Two steps set it up:

  1. 'nkb mcp allow' lets assistants use it. Until then they get no answers.
     'nkb mcp deny' takes it back, also while an app is running, and
     'nkb mcp status' says which it is. The Settings window has the same choice.
  2. 'nkb mcp config' lists the apps it knows, and with the name of one it
     prints what to add there. It changes no settings of the app itself.

The assistant can then ask for test values for a kind of field, for the values
at a limit, for what a text is made of and for why two texts are not equal.
It gets the packs built into nkb, not your own packs or the ones of your team.

The server opens no network connection, writes no file, opens no file the
assistant names, and never types into a window or touches the clipboard. What
the assistant asks for goes to the provider of the assistant, as your
conversation with it does.

Standard output carries only the protocol. Standard error gets one line for each
tool the assistant uses, and never the text it had looked at.

Options:
  -h, --help     Show this help and exit with 0"
    );
}

pub(crate) fn print_emit_help() {
    outln!(
        "\
nkb emit - print a pack's values for a script or a file

Usage:
  nkb emit <pack> [--format json|csv|lines] [--escaped|--raw] [--base64]

Values go to standard output. The account of what came out, and any
note about what a format could not carry, go to standard error - so a
redirected file holds values and nothing else.

{THREE_PLACES}

Formats:
  json     Both forms of every value, and every field. The default,
           because it is the only one that carries the whole catalogue
  csv      One row per value. Escaped by default, because this
           catalogue contains values that destroy CSV files
  lines    One value per line. Refuses a value containing a line
           break by name, rather than splitting it silently

Options:
      --escaped  Print values as a pack file stores them
      --raw      Print values literally
      --base64   Encode values, for channels that damage text
{TEAM_FOLDER_OPTION}
  -h, --help     Show this help and exit with 0"
    );
}

pub(crate) fn print_boundary_help() {
    outln!(
        "\
nkb boundary - make the values that test the rule a field states

Usage:
  nkb boundary [--max-length N] [--min-length N]
               [--unit graphemes|code-points|utf16|bytes]
               [--content text|email|url]
               [--format json|csv|lines] [--escaped|--raw] [--base64]
  nkb boundary [--min-number X] [--max-number X] [--step X]
               [--decimal-separator dot|comma]
               [--format json|csv|lines] [--escaped|--raw] [--base64]
  nkb boundary [--min-date D] [--max-date D]
               [--date-format iso|dotted|day-first|month-first]
               [--format json|csv|lines] [--escaped|--raw] [--base64]

Give the rule the field states and get the values worth trying: nothing,
then just under, exactly at and just over each bound. One run answers one
rule: how long a text may be, which numbers the field takes or which days.

A length comes in six fills, because \"50 characters\" is a different number
in each unit. For a field that checks what it is given, --content email or
url makes addresses of exactly those lengths instead.

A range of numbers also gets zero, the other sign, a number between two
steps and one number written other ways: zeros in front, a plus, a power
of ten, the other decimal sign. Without --step, one step is one unit of
the last place the bounds are written with.

A range of days also gets 29 February when it has one, a day that is in no
calendar, and one day written other ways.

Fills:
  letters        The letter a
  counterstring  Numbers and stars, as in *3*5*7*9*12*. Each number is the
                 place of the star after it, so a field that cut the value
                 shows where it cut
  two-byte       A letter of two bytes (U+0142)
  three-byte     A sign of three bytes (U+20AC)
  four-byte      An emoji of four bytes and two UTF-16 units (U+1F600)
  cluster        A family emoji: one character to the eye, five code points
  email          An e-mail address at example.com, for --content email
  local-part     An e-mail address with 64 or 65 characters before the at
                 sign, where the standard allows 64
  url            A web address at example.com, for --content url
  url-two-byte   The same with letters of two bytes in its path (U+0142)

Units:
  graphemes    Characters as a person counts them. The default
  code-points  Unicode code points
  utf16        UTF-16 units, which a browser's maxlength and JavaScript count
  bytes        Bytes of UTF-8

Counted in graphemes, 50 two-byte letters are 100 bytes and 50 emoji are
100 UTF-16 units, so a field that refuses or cuts them counts something
else. Run again in that unit: a value then has exactly that many units,
padded with the letter a in front, and the limit falls inside the last
character of the value one over it.

Values go to standard output and the account of what came out goes to
standard error. \"within\" says what the rule alone decides: whether the field
takes the value. It is null, an empty cell in CSV, where the rule does not
say, as with 1e2 for 100. A required field still refuses the empty value.

Formats:
  json     The rule and both forms of every value, with its fill and length,
           its number or its day, whether the field takes it and its size
           in all four units. The default
  csv      One row per value, with the same columns. Escaped by default
  lines    One value per line. The empty value is an empty line

Options:
      --max-length N       The most the field takes, from 1 to 100000
      --min-length N       The least the field takes, from 1 to 100000
      --unit               What the limit is counted in (default: graphemes)
      --content            What the field takes (default: text)
      --min-number X       The least number the field takes, such as -5 or
                           0.01, with a dot as the decimal sign
      --max-number X       The most, written the same way
      --step X             The step between two numbers the field takes
      --decimal-separator  The decimal sign the values are written with
                           (default: dot)
      --min-date D         The first day the field takes, as 2026-12-31
      --max-date D         The last day, written the same way
      --date-format        How the values are written: iso as 2026-12-31 (the
                           default), dotted as 31.12.2026, day-first as
                           31/12/2026 or month-first as 12/31/2026
      --escaped            Print values as a pack file stores them
      --raw                Print values literally
      --base64             Encode values, for channels that damage text
  -h, --help               Show this help and exit with 0"
    );
}

pub(crate) fn print_show_help() {
    outln!(
        "\
nkb show - print one pack in full

Usage:
  nkb show <pack> [--team-folder <folder>]

Values are printed ESCAPED, which is the only readable form for a value
made of characters nobody can see. A generated value is printed as its
recipe and is never expanded here. The first line says where the pack
comes from when it is not built in.

{THREE_PLACES}

Options:
{TEAM_FOLDER_OPTION}
  -h, --help     Show this help and exit with 0"
    );
}

pub(crate) fn print_help() {
    outln!(
        "\
nkb {VERSION} - malicious test data, one shortcut away

Usage:
  nkb <command> [options]

Commands:
  packs             List the packs this build can offer
  show <pack>       Print one pack in full
  emit <pack>       Print a pack's values for a script or a file
  boundary          Make the values that test the rule a field states
  send              Type one value into the focused field
  lint <file>       Check a pack file against the format rules
  fmt <file>        Rewrite a pack file in canonical shape
  new-pack <name>   Write the skeleton for a new pack
  tool <name>       Look at a text with a tool: nkb tool lists them
  mcp               Offer the catalogue to an AI assistant app

Options:
  -h, --help        Show this help and exit with 0
      --version     Print the version and exit with 0

The graphical interface is a separate executable: nkb-gui"
    );
}

pub(crate) fn print_new_pack_help() {
    outln!(
        "\
nkb new-pack - write the skeleton for a new pack

Usage:
  nkb new-pack <name>

The name becomes both the file name and the pack identifier, so it has
to be lower case letters, digits and hyphens, starting with a letter.
The file is written in the current folder and never over an existing one.

Options:
  -h, --help     Show this help and exit with 0"
    );
}

pub(crate) fn print_lint_help() {
    outln!(
        "\
nkb lint - check a pack file against the format rules

Usage:
  nkb lint <file.toml> [--json] [--explain]

Options:
      --json     Write the verdict as JSON, and nothing else
      --explain  List every rule and whether this build checks it
  -h, --help     Show this help and exit with 0

Exit codes:
  0  the pack passed every rule this build checks
  1  the pack broke at least one blocking rule
  2  the command was called wrongly
  3  there is no pack file to read at that path
  5  the file is there and could not be read, or the verdict
     could not be written to standard output"
    );
}

pub(crate) fn print_fmt_help() {
    outln!(
        "\
nkb fmt - rewrite a pack file in canonical shape

Usage:
  nkb fmt <file.toml> [--dry-run]

Puts the fields of each table in the order the format defines and lines
up the equals signs. Comments, blank lines and the order of the values
themselves are left exactly as they are - the order of the values is the
order a tester meets them.

Options:
      --dry-run  Say what would change and write nothing
  -h, --help     Show this help and exit with 0

Exit codes:
  0  the file is in shape, or was put in shape
  1  the file is not TOML, so there was nothing to put in order
  2  the command was called wrongly
  3  there is no pack file to read at that path
  4  formatting would have changed a value, so nothing was written
  5  the file could not be read or written, or standard output
     could not be written"
    );
}

pub(crate) fn print_tool_help() {
    let mut tools = String::new();
    for tool in nkb_app::Tool::ALL {
        let (name, line) = (crate::tool::name(tool), crate::tool::line(tool));
        tools.push_str(&format!("  {name:<10} {line}\n"));
    }
    outln!(
        "\
nkb tool - tools for looking closely at a text

Usage:
  nkb tool <name> [options]

Commands:
{tools}
Run 'nkb tool <name> --help' to see what a tool takes.

Options:
  -h, --help     Show this help and exit with 0"
    );
}

pub(crate) fn print_tool_inspect_help() {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    outln!(
        "\
nkb tool inspect - show every character of a text

Usage:
  nkb tool inspect <text> [--json]
  nkb tool inspect --file <file> [--json]
  <command> | nkb tool inspect [--json]

One line for every character: the grapheme it belongs to, the character
(written the way a pack file writes it when it cannot be seen), its code
point, general category, bytes in UTF-8, units in UTF-16 and name. Above
them, the four counts of the text and what it holds that is hard to see:
a space at either end, characters of no width, controls that reorder text.

Nothing is taken away. A byte order mark is a character, and so is the
line ending a pipe adds. Bytes that are not UTF-8 and lone UTF-16
surrogates are shown where they stand and counted apart.

Options:
      --file <file>  Read the text from this file, at most 1 MiB
      --json         Write the answer as JSON, and nothing else
  -h, --help         Show this help and exit with 0

Without a text or --file the command reads standard input, at most 1 MiB.
A text that starts with - comes after --, as in: nkb tool inspect -- -1
Windows PowerShell 5.1 sends a pipe to a program in ASCII, so every other
character arrives as a question mark. Use --file there, or PowerShell 7.
Names and categories come from Unicode {major}.{minor}.{patch}.

Exit codes:
  0  the text was inspected
  2  the command was called wrongly
  3  there is no file at that path
  5  the file or standard input could not be read or holds more than
     1 MiB, or the answer could not be written to standard output"
    );
}

pub(crate) fn print_tool_compare_help() {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    outln!(
        "\
nkb tool compare - compare two texts

Usage:
  nkb tool compare <first> <second> [--json]
  nkb tool compare --file <file> --file <file> [--json]
  <command> | nkb tool compare <second> [--json]

First one sentence: the texts are identical, the same after NFC (the same
characters written with different code points), the same after NFKC
(fullwidth letters, ligatures and the like folded into plain ones), the
same but for white space at the start or the end, the same but for
characters that cannot be seen, or different. Then where they differ:
each character taken out of the first text, and each put in its place
from the second, with its position, code point, bytes and name.

A text is a word or a file, in the order given, and either may be a file.
With one text given and something piped in, the pipe is the first text.
Texts that differ in more than 1000 characters are not listed, only
judged.

Options:
      --file <file>  Read a text from this file, at most 1 MiB
      --json         Write the answer as JSON, and nothing else
  -h, --help         Show this help and exit with 0

A text that starts with - comes after --, as in: nkb tool compare -- -1 -2
Windows PowerShell 5.1 sends a pipe to a program in ASCII, so every other
character arrives as a question mark. Use --file there, or PowerShell 7.
Names and normalization come from Unicode {major}.{minor}.{patch}.

Exit codes:
  0  the texts are identical
  1  the texts are not identical, whatever the first sentence says
  2  the command was called wrongly
  3  there is no file at that path
  5  a file or standard input could not be read or holds more than
     1 MiB, or the answer could not be written to standard output"
    );
}
