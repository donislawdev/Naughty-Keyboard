//! The help of `nkb` and of each of its commands - out of `main.rs`, which
//! stands at the ceiling of `D113`. Every word here is also on the website:
//! `tests/site_facts.rs` reads each help and fails while the site says
//! something else.

use crate::VERSION;
use crate::output::outln;

/// The option every command that reads the catalogue takes (`D173`), worded
/// once.
fn team_folder_option() {
    outln!("      --team-folder <folder>  Read the team's packs from this folder instead");
    outln!("                 of the one the settings file names. A relative path is");
    outln!("                 read from the current folder");
}

/// Where packs come from, said once for the commands that read them.
fn three_places() {
    outln!("Packs come from three places: the ones built in, the team folder (from");
    outln!("--team-folder or the settings file) and your own folder beside the");
    outln!("settings file. A pack in a folder is used instead of a built-in pack of");
    outln!("the same name, and an own pack instead of a team pack.");
}

pub(crate) fn print_packs_help() {
    outln!("nkb packs - list the packs this build can offer");
    outln!();
    outln!("Usage:");
    outln!("  nkb packs [--team-folder <folder>]");
    outln!();
    three_places();
    outln!();
    outln!("Every run also states which pack sources were read and which were not,");
    outln!("because a list drawn from one source looks exactly like a complete one.");
    outln!();
    outln!("Options:");
    team_folder_option();
    outln!("  -h, --help     Show this help and exit with 0");
}

pub(crate) fn print_send_help() {
    outln!("nkb send - type one value into the focused field");
    outln!();
    outln!("Usage:");
    outln!("  nkb send <pack> [--index N] [--delay S] [--clear] [--team-folder <folder>]");
    outln!("  nkb send [--max-length N] [--min-length N] [--unit U] --index N");
    outln!("           [--delay S] [--clear]");
    outln!();
    outln!("Put one value into whatever field has the keyboard focus: a value of a");
    outln!("pack, or one of the values nkb boundary makes for a length limit.");
    outln!();
    three_places();
    outln!();
    outln!("A limit takes the place of the pack. Its values are the ones nkb boundary");
    outln!("prints for the same limit, in the same order, and --index says which one,");
    outln!("so it is needed. After the value the command says whether a field that");
    outln!("keeps to the limit should take it.");
    outln!();
    outln!("Options:");
    outln!("  --index N      which value, counting from 1 in the pack's own order");
    outln!("                 (default: 1), or in the order nkb boundary prints the");
    outln!("                 values of a limit (needed then). The order of values is");
    outln!("                 the order of testing.");
    outln!("  --max-length N  the most the field takes, from 1 to 100000: type a value");
    outln!("                 made for this limit instead of a value of a pack");
    outln!("  --min-length N  the least the field takes, from 1 to 100000");
    outln!("  --unit U       what the limit is counted in: graphemes (the default),");
    outln!("                 code-points, utf16 or bytes");
    outln!("  --delay S      seconds to wait first, so you can focus the target");
    outln!("                 (default: 3). Use 0 when something else focuses it.");
    outln!("  --clear        press Home, Shift+End, Delete first, clearing the current");
    outln!("                 line of the field. Never selects beyond the line, so a");
    outln!("                 multi-line field keeps its other lines. Without this switch");
    outln!("                 the only keys sent are the value's own characters.");
    team_folder_option();
    outln!("  -h, --help     Show this help and exit with 0");
    outln!();
    outln!("The value goes to the focused window, not to standard output.");
    outln!("Everything you read here is on standard error.");
    outln!("Nothing is sent while Ctrl, Alt, Shift or Win is held on the keyboard:");
    outln!("the command waits up to two seconds for them to come up, then refuses.");
    outln!("Nothing is sent to a window running with higher privileges than nkb,");
    outln!("such as an application started as administrator: the system would drop");
    outln!("the keystrokes without a word, so the command refuses and exits with 4.");
    outln!("Nothing is sent when the keyboard focus is on a button, a link, a list item");
    outln!("or a page that is not editable: keys there act on that control, so the");
    outln!("command refuses and exits with 4. Where it cannot tell, it sends.");
    outln!("Press Escape to stop a send in progress: nothing more is typed, the command");
    outln!("says how much arrived and exits with 4. Escape belongs to the command only");
    outln!("while it types - before and after, the key is the application's.");
}

pub(crate) fn print_emit_help() {
    outln!("nkb emit - print a pack's values for a script or a file");
    outln!();
    outln!("Usage:");
    outln!("  nkb emit <pack> [--format json|csv|lines] [--escaped|--raw] [--base64]");
    outln!();
    outln!("Values go to standard output. The account of what came out, and any");
    outln!("note about what a format could not carry, go to standard error - so a");
    outln!("redirected file holds values and nothing else.");
    outln!();
    three_places();
    outln!();
    outln!("Formats:");
    outln!("  json     Both forms of every value, and every field. The default,");
    outln!("           because it is the only one that carries the whole catalogue");
    outln!("  csv      One row per value. Escaped by default, because this");
    outln!("           catalogue contains values that destroy CSV files");
    outln!("  lines    One value per line. Refuses a value containing a line");
    outln!("           break by name, rather than splitting it silently");
    outln!();
    outln!("Options:");
    outln!("      --escaped  Print values as a pack file stores them");
    outln!("      --raw      Print values literally");
    outln!("      --base64   Encode values, for channels that damage text");
    team_folder_option();
    outln!("  -h, --help     Show this help and exit with 0");
}

pub(crate) fn print_boundary_help() {
    outln!("nkb boundary - make the values that test the length limit of a field");
    outln!();
    outln!("Usage:");
    outln!("  nkb boundary [--max-length N] [--min-length N]");
    outln!("               [--unit graphemes|code-points|utf16|bytes]");
    outln!("               [--format json|csv|lines] [--escaped|--raw] [--base64]");
    outln!();
    outln!("Give the limit the field states and get the values worth trying: nothing,");
    outln!("then one under, exactly at and one over each bound. Every length comes in");
    outln!("six fills, because \"50 characters\" is a different number in each unit.");
    outln!();
    outln!("Fills:");
    outln!("  letters        The letter a");
    outln!("  counterstring  Numbers and stars, as in *3*5*7*9*12*. Each number is the");
    outln!("                 place of the star after it, so a field that cut the value");
    outln!("                 shows where it cut");
    outln!("  two-byte       A letter of two bytes (U+0142)");
    outln!("  three-byte     A sign of three bytes (U+20AC)");
    outln!("  four-byte      An emoji of four bytes and two UTF-16 units (U+1F600)");
    outln!("  cluster        A family emoji: one character to the eye, five code points");
    outln!();
    outln!("Units:");
    outln!("  graphemes    Characters as a person counts them. The default");
    outln!("  code-points  Unicode code points");
    outln!("  utf16        UTF-16 units, which a browser's maxlength and JavaScript count");
    outln!("  bytes        Bytes of UTF-8");
    outln!();
    outln!("Counted in graphemes, 50 two-byte letters are 100 bytes and 50 emoji are");
    outln!("100 UTF-16 units, so a field that refuses or cuts them counts something");
    outln!("else. Run again in that unit: a value then has exactly that many units,");
    outln!("padded with the letter a in front, and the limit falls inside the last");
    outln!("character of the value one over it.");
    outln!();
    outln!("Values go to standard output and the account of what came out goes to");
    outln!("standard error. \"within\" says whether the length of a value is inside the");
    outln!("limit and nothing more: a required field still refuses the empty value.");
    outln!();
    outln!("Formats:");
    outln!("  json     Both forms of every value, with its fill, its length, whether it");
    outln!("           is within the limit and its size in all four units. The default");
    outln!("  csv      One row per value, with the same columns. Escaped by default");
    outln!("  lines    One value per line. The empty value is an empty line");
    outln!();
    outln!("Options:");
    outln!("      --max-length N  The most the field takes, from 1 to 100000");
    outln!("      --min-length N  The least the field takes, from 1 to 100000");
    outln!("      --unit          What the limit is counted in (default: graphemes)");
    outln!("      --escaped       Print values as a pack file stores them");
    outln!("      --raw           Print values literally");
    outln!("      --base64        Encode values, for channels that damage text");
    outln!("  -h, --help          Show this help and exit with 0");
}

pub(crate) fn print_show_help() {
    outln!("nkb show - print one pack in full");
    outln!();
    outln!("Usage:");
    outln!("  nkb show <pack> [--team-folder <folder>]");
    outln!();
    outln!("Values are printed ESCAPED, which is the only readable form for a value");
    outln!("made of characters nobody can see. A generated value is printed as its");
    outln!("recipe and is never expanded here. The first line says where the pack");
    outln!("comes from when it is not built in.");
    outln!();
    three_places();
    outln!();
    outln!("Options:");
    team_folder_option();
    outln!("  -h, --help     Show this help and exit with 0");
}

pub(crate) fn print_help() {
    outln!("nkb {VERSION} - malicious test data, one shortcut away");
    outln!();
    outln!("Usage:");
    outln!("  nkb <command> [options]");
    outln!();
    outln!("Commands:");
    outln!("  packs             List the packs this build can offer");
    outln!("  show <pack>       Print one pack in full");
    outln!("  emit <pack>       Print a pack's values for a script or a file");
    outln!("  boundary          Make the values that test the length limit of a field");
    outln!("  send              Type one value into the focused field");
    outln!("  lint <file>       Check a pack file against the format rules");
    outln!("  fmt <file>        Rewrite a pack file in canonical shape");
    outln!("  new-pack <name>   Write the skeleton for a new pack");
    outln!("  tool <name>       Look at a text with a tool: nkb tool lists them");
    outln!();
    outln!("Options:");
    outln!("  -h, --help        Show this help and exit with 0");
    outln!("      --version     Print the version and exit with 0");
    outln!();
    outln!("The graphical interface is a separate executable: nkb-gui");
}

pub(crate) fn print_new_pack_help() {
    outln!("nkb new-pack - write the skeleton for a new pack");
    outln!();
    outln!("Usage:");
    outln!("  nkb new-pack <name>");
    outln!();
    outln!("The name becomes both the file name and the pack identifier, so it has");
    outln!("to be lower case letters, digits and hyphens, starting with a letter.");
    outln!("The file is written in the current folder and never over an existing one.");
    outln!();
    outln!("Options:");
    outln!("  -h, --help     Show this help and exit with 0");
}

pub(crate) fn print_lint_help() {
    outln!("nkb lint - check a pack file against the format rules");
    outln!();
    outln!("Usage:");
    outln!("  nkb lint <file.toml> [--json] [--explain]");
    outln!();
    outln!("Options:");
    outln!("      --json     Write the verdict as JSON, and nothing else");
    outln!("      --explain  List every rule and whether this build checks it");
    outln!("  -h, --help     Show this help and exit with 0");
    outln!();
    outln!("Exit codes:");
    outln!("  0  the pack passed every rule this build checks");
    outln!("  1  the pack broke at least one blocking rule");
    outln!("  2  the command was called wrongly");
    outln!("  3  there is no pack file to read at that path");
    outln!("  5  the file is there and could not be read, or the verdict");
    outln!("     could not be written to standard output");
}

pub(crate) fn print_fmt_help() {
    outln!("nkb fmt - rewrite a pack file in canonical shape");
    outln!();
    outln!("Usage:");
    outln!("  nkb fmt <file.toml> [--dry-run]");
    outln!();
    outln!("Puts the fields of each table in the order the format defines and lines");
    outln!("up the equals signs. Comments, blank lines and the order of the values");
    outln!("themselves are left exactly as they are - the order of the values is the");
    outln!("order a tester meets them.");
    outln!();
    outln!("Options:");
    outln!("      --dry-run  Say what would change and write nothing");
    outln!("  -h, --help     Show this help and exit with 0");
    outln!();
    outln!("Exit codes:");
    outln!("  0  the file is in shape, or was put in shape");
    outln!("  1  the file is not TOML, so there was nothing to put in order");
    outln!("  2  the command was called wrongly");
    outln!("  3  there is no pack file to read at that path");
    outln!("  4  formatting would have changed a value, so nothing was written");
    outln!("  5  the file could not be read or written, or standard output");
    outln!("     could not be written");
}

pub(crate) fn print_tool_help() {
    outln!("nkb tool - tools for looking closely at a text");
    outln!();
    outln!("Usage:");
    outln!("  nkb tool <name> [options]");
    outln!();
    outln!("Commands:");
    for tool in nkb_app::Tool::ALL {
        let (name, line) = (crate::tool::name(tool), crate::tool::line(tool));
        outln!("  {name:<10} {line}");
    }
    outln!();
    outln!("Run 'nkb tool <name> --help' to see what a tool takes.");
    outln!();
    outln!("Options:");
    outln!("  -h, --help     Show this help and exit with 0");
}

pub(crate) fn print_tool_inspect_help() {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    outln!("nkb tool inspect - show every character of a text");
    outln!();
    outln!("Usage:");
    outln!("  nkb tool inspect <text> [--json]");
    outln!("  nkb tool inspect --file <file> [--json]");
    outln!("  <command> | nkb tool inspect [--json]");
    outln!();
    outln!("One line for every character: the grapheme it belongs to, the character");
    outln!("(written the way a pack file writes it when it cannot be seen), its code");
    outln!("point, general category, bytes in UTF-8, units in UTF-16 and name. Above");
    outln!("them, the four counts of the text and what it holds that is hard to see:");
    outln!("a space at either end, characters of no width, controls that reorder text.");
    outln!();
    outln!("Nothing is taken away. A byte order mark is a character, and so is the");
    outln!("line ending a pipe adds. Bytes that are not UTF-8 and lone UTF-16");
    outln!("surrogates are shown where they stand and counted apart.");
    outln!();
    outln!("Options:");
    outln!("      --file <file>  Read the text from this file, at most 1 MiB");
    outln!("      --json         Write the answer as JSON, and nothing else");
    outln!("  -h, --help         Show this help and exit with 0");
    outln!();
    outln!("Without a text or --file the command reads standard input, at most 1 MiB.");
    outln!("A text that starts with - comes after --, as in: nkb tool inspect -- -1");
    outln!("Windows PowerShell 5.1 sends a pipe to a program in ASCII, so every other");
    outln!("character arrives as a question mark. Use --file there, or PowerShell 7.");
    outln!("Names and categories come from Unicode {major}.{minor}.{patch}.");
    outln!();
    outln!("Exit codes:");
    outln!("  0  the text was inspected");
    outln!("  2  the command was called wrongly");
    outln!("  3  there is no file at that path");
    outln!("  5  the file or standard input could not be read or holds more than");
    outln!("     1 MiB, or the answer could not be written to standard output");
}

pub(crate) fn print_tool_compare_help() {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    outln!("nkb tool compare - compare two texts");
    outln!();
    outln!("Usage:");
    outln!("  nkb tool compare <first> <second> [--json]");
    outln!("  nkb tool compare --file <file> --file <file> [--json]");
    outln!("  <command> | nkb tool compare <second> [--json]");
    outln!();
    outln!("First one sentence: the texts are identical, the same after NFC (the same");
    outln!("characters written with different code points), the same after NFKC");
    outln!("(fullwidth letters, ligatures and the like folded into plain ones), the");
    outln!("same but for white space at the start or the end, the same but for");
    outln!("characters that cannot be seen, or different. Then where they differ:");
    outln!("each character taken out of the first text, and each put in its place");
    outln!("from the second, with its position, code point, bytes and name.");
    outln!();
    outln!("A text is a word or a file, in the order given, and either may be a file.");
    outln!("With one text given and something piped in, the pipe is the first text.");
    outln!("Texts that differ in more than 1000 characters are not listed, only");
    outln!("judged.");
    outln!();
    outln!("Options:");
    outln!("      --file <file>  Read a text from this file, at most 1 MiB");
    outln!("      --json         Write the answer as JSON, and nothing else");
    outln!("  -h, --help         Show this help and exit with 0");
    outln!();
    outln!("A text that starts with - comes after --, as in: nkb tool compare -- -1 -2");
    outln!("Windows PowerShell 5.1 sends a pipe to a program in ASCII, so every other");
    outln!("character arrives as a question mark. Use --file there, or PowerShell 7.");
    outln!("Names and normalization come from Unicode {major}.{minor}.{patch}.");
    outln!();
    outln!("Exit codes:");
    outln!("  0  the texts are identical");
    outln!("  1  the texts are not identical, whatever the first sentence says");
    outln!("  2  the command was called wrongly");
    outln!("  3  there is no file at that path");
    outln!("  5  a file or standard input could not be read or holds more than");
    outln!("     1 MiB, or the answer could not be written to standard output");
}
