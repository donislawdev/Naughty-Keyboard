//! The tool promises it opens no network connection, and this is the first
//! thing that looks at the code rather than repeating the claim.
//!
//! The README says it three times and `SECURITY.md` once. Untouchable rule 17
//! puts "sends nothing over the network" first among the negative promises,
//! and none of them is visible in use: a tool that types into somebody else's
//! window and then quietly talks to a server would look exactly like one that
//! does not.
//!
//! # Two questions, two registers
//!
//! **Forbidden** spellings have no legitimate place in this workspace at all:
//! the standard library's sockets, an HTTP client, a name lookup, handing an
//! address to the shell or the browser. Their presence is the finding - with
//! ONE exception, register 3: the links to GitHub, to the support page and to the
//! project's website hand the browser their page, on the tester's click, from one
//! file, and that file may name no other address (the owner's decisions,
//! 2026-10-14 and `D233`). The program still opens no connection - the browser
//! does, where the tester asked it to go.
//!
//! **Watched** spellings are legitimate in named test files and nowhere else:
//! starting a process, and a local socket. Two tests start the `nkb` they were
//! built with, and one stands in for an output that refuses every write with a
//! socket nobody connects. Each use is registered below with its reason, a use
//! anywhere else fails, and the register may only name a test - with ONE
//! exception, register 5: the system's file manager, opened on one of the two
//! pack folders when the tester clicks for it (the owner's decision, `D173`
//! point 2c), from one file per system. It is the one program the product
//! starts, and it opens a folder of this machine or of a share the tester named.
//!
//! Views are read too. Slint has `Platform.open-url(...)`, which hands an
//! address to the system's browser, and a view can call it without a line of
//! Rust.
//!
//! # What this reads
//!
//! Every Rust and Slint file under `crates/`, through the lexer that
//! `hygiene.rs` and `prose_punctuation.rs` share (`repo_text`). Comments are
//! left out, so a rule can be written ABOUT without being reported. String
//! literals are read, because `LoadLibraryW("ws2_32.dll")` is exactly the
//! route a name-only scan of code would miss. A file whose literals list what
//! it refuses - this one, and the binary half of the guard - is registered as
//! such, and its CODE is still read like any other.
//!
//! The browser extension is not read here. Its scripts and its manifest are
//! checked as they ship, after they are built, by `verify` in
//! `extension/build.py`, which reads the bridge `wasm-bindgen` writes as well.
//!
//! The manifests are read for the networking features of `windows-sys`, and
//! `Cargo.lock` against the crates `deny.toml` bans outright. That list lives
//! in `deny.toml` alone: CI asks `cargo deny` the same question on every pull
//! request, and this asks it in every local `cargo test`, from the one list.
//!
//! # What this canNOT prove, said plainly
//!
//! - **It reads source, not binaries.** A dependency that links Winsock would
//!   not appear here. That is the other half of the guard,
//!   `links_nothing_off_the_machine.rs` in `nkb-cli` and in `nkb-gui`, which
//!   reads the import table of each built program.
//! - **It reads what is written, not what runs.** A name assembled at run time
//!   (`concat!`, a format string handed to `LoadLibrary`) defeats it.
//! - **On Linux the toolkit connects where the environment points.** Slint
//!   reaches the X server named by `DISPLAY`, over TCP when it names a host,
//!   and the session bus. That is the desktop the tester runs, not an address
//!   of ours, and it happens in Slint's code, not here.
//! - **Data can leave a machine without a socket** - a file in a synchronised
//!   folder, a value pasted into an issue. Nothing here looks at that.
//!
//! So this is not a proof of silence. That proof is `P1` in
//! `test-strategy.md`: watching the running program from outside. This is a
//! lock on the surface, so nobody adds a way out by accident, and adding one on
//! purpose means editing a register here and writing down why.
//!
//! # The canary is not decoration
//!
//! Every check is pointed at code it must reject and at clean code it must
//! pass. A guard nobody has watched fail is indistinguishable from one that
//! reads nothing.

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod repo_text;

use repo_text::{Literal, Syntax, code, lex, product_tree, relative, workspace_root};
use std::collections::BTreeSet;
use std::path::Path;

// ---------------------------------------------------------------------------
// Register 1: spellings with no legitimate place here
// ---------------------------------------------------------------------------

/// Matched in code and in string literals of every Rust and Slint file, case
/// as written. A prefix covers the `A`, `W` and `Ex` forms of a Windows call.
const FORBIDDEN: &[(&str, &str)] = &[
    ("std::net", "the standard library's network"),
    ("TcpStream", "a TCP connection"),
    ("TcpListener", "a TCP server"),
    ("UdpSocket", "a UDP socket"),
    ("SocketAddr", "a network address"),
    (
        "ToSocketAddrs",
        "a name lookup, which is a network round trip",
    ),
    (
        "to_socket_addrs",
        "a name lookup, which is a network round trip",
    ),
    ("reqwest", "an HTTP client"),
    ("ureq", "an HTTP client"),
    ("hyper::", "an HTTP implementation"),
    ("isahc", "an HTTP client"),
    ("attohttpc", "an HTTP client"),
    ("curl::", "libcurl"),
    ("tokio::net", "an asynchronous network runtime"),
    ("async_std::net", "an asynchronous network runtime"),
    ("webbrowser::", "hands an address to the browser"),
    (
        "open::that",
        "hands an address or a file to the system's opener",
    ),
    (
        "opener::",
        "hands an address or a file to the system's opener",
    ),
    (
        "open_url",
        "Slint's call that hands an address to the browser",
    ),
    ("WinHttp", "WinHTTP, the Windows HTTP stack"),
    ("InternetOpen", "WinINet, the other Windows HTTP stack"),
    ("URLDownloadToFile", "a one-call downloader"),
    ("URLOpen", "the stream form of the same downloader"),
    ("WSAStartup", "Winsock"),
    ("WSASocket", "Winsock"),
    ("getaddrinfo", "a name lookup"),
    ("GetAddrInfo", "a name lookup"),
    ("gethostbyname", "a name lookup"),
    ("DnsQuery", "a name lookup"),
    ("Win32::Networking", "the networking calls of windows-sys"),
    (
        "Win32::NetworkManagement",
        "the network management calls of windows-sys",
    ),
    ("Win32::Web", "the web calls of windows-sys"),
    ("ShellExecute", "hands an address or a program to the shell"),
    ("WinExec", "starts a program through the shell's rules"),
    ("HlinkNavigate", "follows a hyperlink"),
    (
        "NtDeviceIoControlFile",
        "the call beneath Winsock, which reaches a socket without it",
    ),
    (
        "CoCreateInstanceEx",
        "a COM object that may live on another machine",
    ),
    ("NSURLSession", "the macOS HTTP client"),
    ("NSURLConnection", "the older macOS HTTP client"),
    ("CFNetwork", "the macOS network framework"),
    ("CFSocket", "a macOS socket"),
    ("nw_connection", "Network.framework"),
    ("NSWorkspace", "opens an address or a program on macOS"),
    (
        "LSOpen",
        "Launch Services, which opens an address or a program",
    ),
    ("xdg-open", "hands an address to the Linux desktop's opener"),
    (
        "portal.OpenURI",
        "hands an address or a file to the opener of the desktop portal",
    ),
    (
        "org.freedesktop.FileManager1",
        "asks the desktop's file manager to open something",
    ),
    (
        "RustConnection::connect(",
        "the X11 library's own connect, which follows DISPLAY to a host over TCP",
    ),
    (
        "DefaultStream::connect",
        "the X11 library's stream, which opens TCP when DISPLAY names a host",
    ),
    // The bus library of the Wayland route (`zbus`) is given a stream the program opened
    // itself, and never an address: it would follow `tcp:` to a host and start
    // `dbus-launch` for `autolaunch:`. The calls that take or find an address are the
    // ones that could make it do either.
    (
        "Builder::address(",
        "the bus library's own address, which it follows over TCP or starts a program for",
    ),
    (
        "Builder::session(",
        "the session bus, which the bus library finds from the environment",
    ),
    (
        "Builder::system(",
        "the system bus, which the bus library finds from the environment",
    ),
    (
        "Builder::ibus(",
        "the IBus address, which the bus library finds and follows by itself",
    ),
    (
        "Connection::session(",
        "the session bus, which the bus library finds from the environment",
    ),
    (
        "Connection::system(",
        "the system bus, which the bus library finds from the environment",
    ),
    ("tcp_stream(", "a TCP stream handed to the bus library"),
    ("libc::socket", "a socket through the C library"),
    ("libc::connect", "a connection through the C library"),
    ("SYS_socket", "a socket by system call number"),
    ("SYS_connect", "a connection by system call number"),
];

/// Libraries whose only purpose is the network, matched in string literals
/// without regard to case - where `#[link(name = ...)]`, `LoadLibraryW` and a
/// framework path all spell them.
const FORBIDDEN_LIBRARIES: &[(&str, &str)] = &[
    ("ws2_32", "Winsock"),
    ("wsock32", "the old Winsock"),
    ("mswsock", "the Winsock provider"),
    ("winhttp", "WinHTTP"),
    ("wininet", "WinINet"),
    ("urlmon", "the URL moniker library, a downloader"),
    ("dnsapi", "DNS"),
    ("iphlpapi", "the IP helper library"),
    ("websocket.dll", "the Windows WebSocket library"),
    ("network.framework", "Network.framework"),
];

/// In the code of a view. Slint's built-in that opens an address.
const FORBIDDEN_IN_VIEWS: &[(&str, &str)] = &[(
    "open-url",
    "Slint's call that hands an address to the browser",
)];

/// In the literals of a view. Views name files of this package, never an
/// address: the sentence guard of `ui_guard.rs` keeps every other literal out.
const ADDRESS_IN_A_VIEW: (&str, &str) = ("://", "an address in a view");

// ---------------------------------------------------------------------------
// Register 2: spellings legitimate in named test files and nowhere else
// ---------------------------------------------------------------------------

/// Reaching outside this process. `process::Command` and `Command::new`
/// rather than `Command`, which is also the palette's own `live::Command`.
/// `.spawn(` is not here: `nkb-sys` spawns a THREAD with it.
const WATCHED: &[(&str, &str)] = &[
    ("process::Command", "spawn"),
    ("Command::new", "spawn"),
    ("CreateProcess", "spawn"),
    ("posix_spawn", "spawn"),
    ("libc::fork", "spawn"),
    ("execv", "spawn"),
    ("UnixStream", "local-socket"),
    ("UnixDatagram", "local-socket"),
    ("UnixListener", "local-socket"),
    ("unix::net", "local-socket"),
];

/// Every place a watched spelling is allowed, and why. A use anywhere else
/// fails, an entry naming code that is gone fails, and an entry naming a file
/// that is not a test fails.
const ALLOWED: &[(&str, &str, &str)] = &[
    (
        "crates/nkb-cli/tests/closed_output.rs",
        "spawn",
        "runs the `nkb` this test run built, with its output closed, refused or full, to see it \
         keep the exit code it gives with somebody reading. It starts nothing else, and nothing \
         reaches past this machine",
    ),
    (
        "crates/nkb-cli/tests/closed_output.rs",
        "local-socket",
        "on Linux and macOS, a datagram socket that was never connected stands in for an output \
         that refuses every write. It is bound to no address and nothing is sent through it",
    ),
    (
        "crates/nkb-cli/tests/help_lists_every_command.rs",
        "spawn",
        "runs the `nkb` this test run built to ask each command for its help, and reads what it \
         answers. It starts nothing else, and nothing reaches past this machine",
    ),
    (
        "crates/nkb-cli/tests/mcp_conversations.rs",
        "spawn",
        "runs the `nkb mcp` this test run built and talks to it over its standard input and \
         output, as an assistant app does. It starts nothing else, and nothing reaches past this \
         machine",
    ),
    (
        "crates/nkb-cli/tests/random_input.rs",
        "spawn",
        "runs the `nkb` this test run built with random command lines and damaged pack files, to \
         see that none of them crashes it. The commands are a closed list without `send`, and \
         nothing reaches past this machine",
    ),
    (
        "crates/nkb-cli/tests/site_facts.rs",
        "spawn",
        "runs the `nkb` this test run built for its version and the help of every command, which \
         the project website shows word for word. It starts nothing else, and nothing reaches \
         past this machine",
    ),
];

// ---------------------------------------------------------------------------
// Register 3: the addresses the product hands to the browser
// ---------------------------------------------------------------------------

/// The one forbidden spelling the PRODUCT may use: the file, the spelling, the
/// addresses the file may name, and why. Every address literal in that file
/// must be one of these, and the spelling anywhere else is forbidden as
/// before - the canary below watches both refusals.
const GRANTED_TO_THE_PRODUCT: (&str, &str, &[&str], &str) = (
    "crates/nkb-gui/src/web_pages.rs",
    "webbrowser::",
    &[
        "https://github.com/donislawdev/Naughty-Keyboard",
        "https://donislawdev.com/support/",
        "https://naughtykeyboard.donislawdev.com/",
    ],
    "GitHub, Donate and the links of the help open the project's repository, the support page \
     and a page of the project's website in the default browser, on the tester's click alone \
     (the owner's decisions of 2026-10-14 and D233). The browser makes the connection, the \
     program makes none",
);

/// Spellings of register 1 that one file of the product may use, with the reason. They
/// are names that look like the network and are not, and each is held to live code
/// like the grants above. The network types themselves stay forbidden by name in the
/// granted file as in every other: only this spelling is opened.
const SPELLINGS_GRANTED_TO_THE_PRODUCT: &[(&str, &str, &str)] = &[(
    "crates/nkb-sys/src/linux/bus.rs",
    "std::net",
    "`std::net::Shutdown` is the argument of `UnixStream::shutdown`, which shuts the file \
     socket of a bus of this machine (the input method daemon, the session bus) when a call \
     runs past its deadline. The enum lives in `std::net` for historical reasons and has \
     nothing to do with the network: `TcpStream`, `SocketAddr` and the rest stay forbidden \
     here as everywhere",
)];

/// Whether `name` is the spelling granted to the file `rel`.
fn granted(rel: &str, name: &str) -> bool {
    (rel == GRANTED_TO_THE_PRODUCT.0 && name == GRANTED_TO_THE_PRODUCT.1)
        || SPELLINGS_GRANTED_TO_THE_PRODUCT
            .iter()
            .any(|(file, spelling, _)| *file == rel && *spelling == name)
        || opens_the_file_manager(rel, name)
}

// ---------------------------------------------------------------------------
// Register 4: the local sockets the product opens
// ---------------------------------------------------------------------------

/// The local sockets the PRODUCT may open: the file, the call, and why. On Linux
/// `nkb send` types through the X server of this machine (`D145`), and the way there
/// is a Unix socket. It leaves the machine nowhere: the address is built from the
/// display NUMBER by `linux_rules::socket_path`, a `DISPLAY` that names a host is
/// refused before any connection (`parse_display`), and the library's own `connect`,
/// which would follow it over TCP, is forbidden above.
///
/// On a Wayland session the same command hands the text to the input method daemon
/// of the desktop, which listens on a file socket of the person's configuration
/// directory. The path is read from the daemon's own address file by
/// `linux_ibus_rules::socket_in_address`, which accepts `unix:path=...` and refuses
/// every other form (`tcp:`, `nonce-tcp:`, the abstract namespace) BEFORE any
/// connection, and the stream is opened in the granted file and handed to the bus
/// library, which therefore never reads an address and never follows one to a host.
const LOCAL_SOCKETS_GRANTED_TO_THE_PRODUCT: &[(&str, &str, &str)] = &[
    (
        "crates/nkb-sys/src/linux/connect.rs",
        "UnixStream::connect(socket_path(address))",
        "nkb send on Linux types through the X server of this machine, reached by the Unix \
         socket /tmp/.X11-unix/X<N>. The path is built from the display number alone, a \
         DISPLAY that names a host is refused before a connection is made, and the X11 \
         library's own connect (TCP) is forbidden",
    ),
    (
        "crates/nkb-sys/src/linux/bus.rs",
        "UnixStream::connect(path)",
        "on a Wayland session nkb send hands the text to the IBus daemon of this machine, \
         reached by the file socket its own address file names, and the palette asks the \
         portal of the desktop for its shortcuts over the session bus, a file socket too. \
         Only a `unix:path=` address is accepted for either, TCP and the abstract namespace \
         are refused before a connection is made, and the stream is opened here and given to \
         the bus library, which never sees an address",
    ),
];

// ---------------------------------------------------------------------------
// Register 5: the file manager, the one program the product starts
// ---------------------------------------------------------------------------

/// The file manager of each system, which the main window opens on one of the
/// two pack folders when the tester clicks for it (`D173` point 2c, `D175`):
/// the one program the PRODUCT starts, in one file per system. Each entry is the
/// file, the spelling or the kind of watched spelling it may use there, a word the
/// file must hold so the grant stays tied to live code (the program it starts, or
/// the call it makes), and why. Everywhere else the spelling stays forbidden or
/// unregistered as before, and the granted files are refused the network and the
/// shell like any other - the canary below watches all of it.
const FILE_MANAGER_GRANTED_TO_THE_PRODUCT: &[(&str, &str, &str, &str)] = &[
    (
        "crates/nkb-sys/src/folders/win32.rs",
        "spawn",
        "\"explorer.exe\"",
        "Windows: Explorer, from the system's own Windows directory and never by name, with \
         the folder as its one argument in quotes. The folder was found to be one before, \
         and a path that holds a quote is refused beside the command line, so nothing of it \
         can be read as Explorer's own switches (measured: tools/sondy/explorer-sciezki.ps1)",
    ),
    (
        "crates/nkb-sys/src/macos/folders.rs",
        "NSWorkspace",
        "c\"openURL:\"",
        "macOS: Finder, through `openURL:` with the folder's file address. A package, which \
         `openURL:` would open - an application started - is shown selected in its folder \
         instead, so nothing in it runs",
    ),
    (
        "crates/nkb-sys/src/linux/folders.rs",
        "org.freedesktop.FileManager1",
        "\"ShowFolders\"",
        "Linux: the desktop's file manager, asked on the session bus to show the folder's \
         file address. The bus starts it by the desktop's own entry when it is not running, \
         and the connection is the file socket the shortcuts already use",
    ),
];

/// Whether the file `rel` is granted `name` - a spelling or a kind of watched
/// spelling - by register 5.
fn opens_the_file_manager(rel: &str, name: &str) -> bool {
    FILE_MANAGER_GRANTED_TO_THE_PRODUCT
        .iter()
        .any(|(file, spelling, _, _)| *file == rel && *spelling == name)
}

/// Files whose string literals NAME what they refuse, so their literals are not
/// read for either register. Their code is read like any other file's.
const REFUSING: &[(&str, &str)] = &[
    (
        "crates/nkb-core/tests/nothing_reaches_the_network.rs",
        "this guard, which names every spelling it refuses and the code its canary must reject",
    ),
    (
        "crates/nkb-cli/tests/imports/mod.rs",
        "the binary half of this guard, which names the libraries and functions it refuses to \
         find in the built programs. Naming a library in order to refuse it is the opposite of \
         linking it",
    ),
];

// ---------------------------------------------------------------------------
// The scan itself, as pure functions over one file's text
// ---------------------------------------------------------------------------

/// One finding: which register was broken, the spelling and what it means, and
/// the line.
type Finding = (&'static str, String, usize);

/// Every place `needle` stands in `haystack`, as byte offsets.
fn offsets(haystack: &str, needle: &str, fold_case: bool) -> Vec<usize> {
    if fold_case {
        let lower = haystack.to_ascii_lowercase();
        let needle = needle.to_ascii_lowercase();
        lower.match_indices(&needle).map(|(at, _)| at).collect()
    } else {
        haystack.match_indices(needle).map(|(at, _)| at).collect()
    }
}

fn is_allowed(rel: &str, kind: &str) -> bool {
    ALLOWED
        .iter()
        .any(|(file, granted, _)| *file == rel && *granted == kind)
        || (kind == "local-socket"
            && LOCAL_SOCKETS_GRANTED_TO_THE_PRODUCT
                .iter()
                .any(|(file, _, _)| *file == rel))
        || opens_the_file_manager(rel, kind)
}

fn refuses(rel: &str) -> bool {
    REFUSING.iter().any(|(file, _)| *file == rel)
}

/// The findings in one piece of text: a line of code, or a literal. `line_of`
/// turns a byte offset into the line it stands on.
fn findings_in(
    text: &str,
    syntax: Syntax,
    literal: bool,
    rel: &str,
    line_of: &dyn Fn(usize) -> usize,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut forbid = |list: &[(&'static str, &'static str)], fold: bool| {
        for (name, what) in list.iter().copied() {
            if granted(rel, name) {
                continue;
            }
            for at in offsets(text, name, fold) {
                out.push(("forbidden", format!("{name} ({what})"), line_of(at)));
            }
        }
    };
    forbid(FORBIDDEN, false);
    if literal {
        forbid(FORBIDDEN_LIBRARIES, true);
    }
    if syntax == Syntax::Slint && literal {
        forbid(&[ADDRESS_IN_A_VIEW], false);
    }
    if syntax == Syntax::Slint && !literal {
        forbid(FORBIDDEN_IN_VIEWS, false);
    }
    for (name, kind) in WATCHED.iter().copied() {
        if is_allowed(rel, kind) {
            continue;
        }
        for at in offsets(text, name, false) {
            out.push(("unregistered", format!("{name} ({kind})"), line_of(at)));
        }
    }
    out
}

/// One literal's text, and the line each of its bytes stands on.
fn literal_text(literal: &Literal) -> (String, Vec<usize>) {
    let mut text = String::new();
    let mut lines = Vec::new();
    for &(c, line) in &literal.chars {
        text.push(c);
        lines.extend(std::iter::repeat_n(line, c.len_utf8()));
    }
    (text, lines)
}

/// Every finding in one file. A pure function over text, so the canary can
/// point it at code that is not in the repository at all.
fn findings(syntax: Syntax, source: &str, rel: &str) -> Vec<Finding> {
    let lexed = lex(syntax, source);
    let mut out = Vec::new();
    for (index, line) in code(source, &lexed).lines().enumerate() {
        out.extend(findings_in(line, syntax, false, rel, &|_| index + 1));
    }
    if refuses(rel) {
        return out;
    }
    for literal in &lexed.literals {
        let (text, lines) = literal_text(literal);
        let line_of = |at: usize| lines.get(at).copied().unwrap_or(literal.first_line);
        out.extend(findings_in(&text, syntax, true, rel, &line_of));
        // The granted file hands the browser its named addresses: any other
        // is a finding, so the grant cannot carry another page in later.
        if rel == GRANTED_TO_THE_PRODUCT.0
            && text.contains("://")
            && !GRANTED_TO_THE_PRODUCT.2.contains(&text.as_str())
        {
            out.push(("address", text.clone(), literal.first_line));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Reading the workspace
// ---------------------------------------------------------------------------

/// Every Rust and Slint file under `crates/`, with its path from the root.
fn scanned_files() -> Vec<(String, Syntax, String)> {
    let root = workspace_root();
    let mut out = Vec::new();
    for (path, syntax) in product_tree(&root).files {
        let rel = relative(&root, &path);
        if !rel.starts_with("crates/") || !matches!(syntax, Syntax::Rust | Syntax::Slint) {
            continue;
        }
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{rel} must be readable: {e}"));
        out.push((rel, syntax, text));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{} must be readable: {e}", path.display()))
}

// ---------------------------------------------------------------------------
// N1. Nothing reaches outside the registers
// ---------------------------------------------------------------------------

#[test]
fn nothing_reaches_the_network_outside_the_named_exceptions() {
    let files = scanned_files();
    let mut offenders = Vec::new();
    for (rel, syntax, text) in &files {
        for (kind, detail, line) in findings(*syntax, text, rel) {
            offenders.push(format!("{rel}:{line} {kind}: {detail}"));
        }
    }
    let rust = files.iter().filter(|f| f.1 == Syntax::Rust).count();
    let views = files.iter().filter(|f| f.1 == Syntax::Slint).count();
    println!("network scan: {rust} Rust files, {views} Slint files");

    // Literals, not counts derived from what they check: 138 Rust files and 14
    // views when this was written. Fewer means the scan stopped reading where
    // the code is, which would look exactly like a clean workspace.
    assert!(rust >= 130, "the network scan read only {rust} Rust files");
    assert!(
        views >= 12,
        "the network scan read only {views} Slint files"
    );
    assert!(
        offenders.is_empty(),
        "the tool promises it opens no network connection. Either this is a mistake, or the \
         register at the top of nothing_reaches_the_network.rs needs an entry saying why it is \
         not: {offenders:#?}"
    );
}

/// Register 3 opens its named addresses from one file, and the canary sees
/// both refusals: the granted spelling in any other file, and another address
/// in the granted one. Then the grant is held to live code, so a file that gave
/// a page up does not keep its door open.
#[test]
fn the_one_grant_to_the_product_opens_its_named_addresses_and_nothing_else() {
    let (file, spelling, addresses, reason) = GRANTED_TO_THE_PRODUCT;
    assert!(!reason.is_empty());
    let source = read(&workspace_root().join(file));
    assert!(
        source.contains(spelling),
        "{file} no longer opens a page - remove register 3 rather than keep the door open"
    );
    for address in addresses {
        let right = format!(
            "pub const PAGE: &str = \"{address}\";\nfn open() {{ let _ = {spelling}open(PAGE); }}\n"
        );
        assert_eq!(findings(Syntax::Rust, &right, file), Vec::new());
        assert!(
            findings(Syntax::Rust, &right, "crates/nkb-gui/src/about.rs")
                .iter()
                .any(|finding| finding.0 == "forbidden"),
            "the grant is for one file, and the same call anywhere else is forbidden"
        );
        let other = right.replace(address, "https://example.invalid/");
        assert!(
            findings(Syntax::Rust, &other, file)
                .iter()
                .any(|finding| finding.0 == "address"),
            "the granted file named an address other than the ones granted"
        );
        assert!(
            source.contains(address),
            "{file} no longer names {address} - take it out of register 3 rather than keep the \
             door open"
        );
    }
}

/// Register 4 opens one call from each of its files. The canary sees both refusals -
/// the socket in any other file, and TCP in a granted one - and every grant is held
/// to live code, so a file that stopped using the socket does not keep it open.
#[test]
fn the_local_sockets_of_the_product_are_the_x_server_and_the_input_method_and_nothing_else() {
    assert_eq!(
        LOCAL_SOCKETS_GRANTED_TO_THE_PRODUCT.len(),
        2,
        "a third local socket is a decision to write down here, not a line to add"
    );
    for (file, call, reason) in LOCAL_SOCKETS_GRANTED_TO_THE_PRODUCT {
        assert!(!reason.is_empty());
        let source = read(&workspace_root().join(file));
        assert!(
            source.contains(call),
            "{file} no longer opens the socket this way - take register 4 out rather than keep \
             the door open, or change the call here on purpose"
        );
        let right = format!("fn open(address: Display) {{ let _ = {call}; }}\n");
        assert_eq!(findings(Syntax::Rust, &right, file), Vec::new(), "{file}");
        assert!(
            findings(Syntax::Rust, &right, "crates/nkb-sys/src/linux/send.rs")
                .iter()
                .any(|finding| finding.0 == "unregistered"),
            "the socket is for the granted files, and the same call anywhere else is unregistered"
        );
        let tcp = "fn open(a: A) { let _ = TcpStream::connect(a); }\n";
        assert!(
            findings(Syntax::Rust, tcp, file)
                .iter()
                .any(|finding| finding.0 == "forbidden"),
            "a granted file may open a Unix socket and never a TCP one: {file}"
        );
    }
}

/// A spelling granted to one file is live code there, opens nothing else in that file
/// and is forbidden in every other file.
#[test]
fn a_spelling_granted_to_one_file_is_forbidden_everywhere_else() {
    for (file, spelling, reason) in SPELLINGS_GRANTED_TO_THE_PRODUCT {
        assert!(!reason.is_empty());
        let source = read(&workspace_root().join(file));
        assert!(
            source.contains(spelling),
            "{file} no longer uses {spelling} - take the grant out rather than keep the door \
             open"
        );
        let shutdown = "use std::net::Shutdown;\n";
        assert_eq!(findings(Syntax::Rust, shutdown, file), Vec::new(), "{file}");
        assert!(
            findings(Syntax::Rust, shutdown, "crates/nkb-sys/src/linux/send.rs")
                .iter()
                .any(|finding| finding.0 == "forbidden"),
            "the spelling is for the granted file only"
        );
        let tcp = "use std::net::TcpStream;\n";
        assert!(
            findings(Syntax::Rust, tcp, file)
                .iter()
                .any(|finding| finding.0 == "forbidden"),
            "the granted file may name Shutdown and never a network type: {file}"
        );
    }
}

/// Register 5 lets one file per system start the file manager, and the canary sees
/// every refusal: the same spelling in any other file, and the network and the
/// shell in a granted one. Each grant is held to live code, and Explorer stays the
/// one program the Windows file starts.
#[test]
fn the_file_manager_is_the_one_program_the_product_starts_from_one_file_per_system() {
    assert_eq!(
        FILE_MANAGER_GRANTED_TO_THE_PRODUCT.len(),
        3,
        "a second program the product starts is a decision to write down here, not a line \
         to add"
    );
    for (file, spelling, held, reason) in FILE_MANAGER_GRANTED_TO_THE_PRODUCT {
        assert!(!reason.is_empty());
        let source = read(&workspace_root().join(file));
        assert!(
            source.contains(held),
            "{file} no longer holds {held} - take register 5 out rather than keep the door open"
        );
        let use_of_it = if *spelling == "spawn" {
            String::from("let c = Command::new(program);\n")
        } else {
            format!("let c = class(c\"{spelling}\");\n")
        };
        assert_eq!(
            findings(Syntax::Rust, &use_of_it, file),
            Vec::new(),
            "{file}"
        );
        assert!(
            !findings(Syntax::Rust, &use_of_it, "crates/nkb-sys/src/linux/send.rs").is_empty(),
            "the grant is for {file} alone, and the same spelling anywhere else is refused"
        );
        for refused in [
            "let s = TcpStream::connect(a);\n",
            "ShellExecuteW(0, verb, file, none, none, 1);\n",
        ] {
            assert!(
                findings(Syntax::Rust, refused, file)
                    .iter()
                    .any(|finding| finding.0 == "forbidden"),
                "a granted file is refused the network and the shell like any other: {file}"
            );
        }
    }
    let windows = read(&workspace_root().join(FILE_MANAGER_GRANTED_TO_THE_PRODUCT[0].0));
    assert_eq!(
        windows.matches("Command::new(").count(),
        1,
        "Explorer is the one program the Windows file starts"
    );
}

// ---------------------------------------------------------------------------
// N2. The register grants nothing to the product
// ---------------------------------------------------------------------------

/// The registered files that are not tests. A test may start the program it
/// was built with. The program starts nothing and opens nothing.
fn grants_outside_tests<'a>(files: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    files
        .filter(|file| !file.split('/').any(|part| part == "tests"))
        .collect()
}

#[test]
fn the_registers_name_only_tests() {
    let granted = ALLOWED.iter().map(|(file, _, _)| *file);
    let refusing = REFUSING.iter().map(|(file, _)| *file);
    let outside = grants_outside_tests(granted.chain(refusing));
    assert!(
        outside.is_empty(),
        "the registers may only name tests. The product itself starts no process and opens no \
         socket, and a grant to a file of the product would be a different product: {outside:?}"
    );
}

// ---------------------------------------------------------------------------
// N3. No crate deny.toml bans outright is in the lock file
// ---------------------------------------------------------------------------

/// The crates `deny.toml` bans everywhere: the `deny` entries without
/// `wrappers`. An entry WITH wrappers bans a crate in some places only (the
/// toolkit outside `nkb-gui`), which only `cargo deny` can see.
fn absolute_bans(deny_toml: &str) -> Vec<String> {
    deny_toml
        .lines()
        .map(str::trim)
        .filter(|line| !line.contains("wrappers"))
        .filter_map(|line| line.strip_prefix("{ crate = \""))
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_string)
        .collect()
}

/// Every package name in a lock file.
fn locked_names(lock: &str) -> BTreeSet<String> {
    lock.lines()
        .filter_map(|line| line.strip_prefix("name = \""))
        .map(|rest| rest.trim_end_matches('"').to_string())
        .collect()
}

#[test]
fn no_crate_banned_in_deny_toml_is_in_the_lock_file() {
    let root = workspace_root();
    let bans = absolute_bans(&read(&root.join("deny.toml")));
    let locked = locked_names(&read(&root.join("Cargo.lock")));
    println!(
        "lock scan: {} bans, {} locked packages",
        bans.len(),
        locked.len()
    );

    // 15 bans and 524 package names when this was written.
    assert!(
        bans.len() >= 12,
        "read only {} bans from deny.toml",
        bans.len()
    );
    assert!(
        bans.iter().any(|b| b == "reqwest"),
        "the bans read from deny.toml do not include reqwest - the scan reads the wrong lines"
    );
    assert!(
        locked.len() >= 400,
        "read only {} names from Cargo.lock",
        locked.len()
    );
    let found: Vec<&String> = bans.iter().filter(|b| locked.contains(*b)).collect();
    assert!(
        found.is_empty(),
        "a crate that deny.toml bans because it speaks to a network is in Cargo.lock: {found:?}"
    );
}

// ---------------------------------------------------------------------------
// N4. No manifest enables a networking feature of windows-sys
// ---------------------------------------------------------------------------

/// Feature names that switch on a network API of `windows-sys` or `windows`.
const NETWORK_FEATURES: &[&str] = &[
    "\"Win32_Networking",
    "\"Win32_NetworkManagement",
    "\"Win32_Web",
    "\"Web_",
];

/// The networking features one manifest enables, comments left out.
fn network_features(manifest: &str) -> Vec<String> {
    manifest
        .lines()
        .map(|line| line.split('#').next().unwrap_or("").trim())
        .filter(|line| NETWORK_FEATURES.iter().any(|f| line.contains(f)))
        .map(str::to_string)
        .collect()
}

#[test]
fn no_manifest_enables_a_networking_feature() {
    let root = workspace_root();
    let mut manifests = vec![root.join("Cargo.toml")];
    for entry in std::fs::read_dir(root.join("crates")).expect("a crates folder") {
        let manifest = entry.expect("a directory entry").path().join("Cargo.toml");
        if manifest.is_file() {
            manifests.push(manifest);
        }
    }
    let mut offenders = Vec::new();
    let mut seen_features = false;
    for manifest in &manifests {
        let text = read(manifest);
        seen_features |= text.contains("\"Win32_UI_Input_KeyboardAndMouse\"");
        for line in network_features(&text) {
            offenders.push(format!("{}: {line}", relative(&root, manifest)));
        }
    }
    assert!(
        manifests.len() >= 7,
        "read only {} manifests",
        manifests.len()
    );
    assert!(
        seen_features,
        "no manifest held the feature list of windows-sys - the scan reads the wrong files"
    );
    assert!(
        offenders.is_empty(),
        "a networking feature of windows-sys was enabled. The features are enumerated one by one \
         precisely so that reaching Winsock or WinHTTP through windows-sys needs a line this \
         check can refuse: {offenders:?}"
    );
}

// ---------------------------------------------------------------------------
// N5. The registers describe code that exists
// ---------------------------------------------------------------------------

/// What is stale in the registers, given each named file's text (`None` when
/// the file is gone).
fn stale_entries(text_of: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let mut stale = Vec::new();
    for (file, kind, _) in ALLOWED.iter().copied() {
        let Some(text) = text_of(file) else {
            stale.push(format!(
                "{file} is gone but still holds a {kind} permission"
            ));
            continue;
        };
        let lexed = lex(Syntax::Rust, &text);
        let code = code(&text, &lexed);
        let uses = WATCHED
            .iter()
            .any(|(name, k)| *k == kind && code.contains(name));
        if !uses {
            stale.push(format!("{file} no longer uses anything of kind '{kind}'"));
        }
    }
    for (file, _) in REFUSING.iter().copied() {
        let Some(text) = text_of(file) else {
            stale.push(format!(
                "{file} is gone but is still registered as refusing"
            ));
            continue;
        };
        let mut names = FORBIDDEN.iter().chain(FORBIDDEN_LIBRARIES);
        if !names.any(|(name, _)| text.contains(name)) {
            stale.push(format!("{file} no longer names anything it refuses"));
        }
    }
    stale
}

#[test]
fn every_registered_exception_still_names_live_code() {
    let root = workspace_root();
    let stale = stale_entries(&|file| std::fs::read_to_string(root.join(file)).ok());
    assert!(
        stale.is_empty(),
        "a permission outlived the code it was granted for. A register that keeps dead entries is \
         one nobody has read since the code moved: {stale:?}"
    );
}

// ---------------------------------------------------------------------------
// N6. The canary, in both directions
// ---------------------------------------------------------------------------

/// Code this scanner exists to reject, one case per shape, as a file of the
/// product. A canary that only tries the spelling the author had in mind
/// proves nothing about the ones they did not.
const BAD_RUST: &[(&str, &str, &str)] = &[
    (
        "the module path",
        "use std::net::ToSocketAddrs as _;",
        "forbidden",
    ),
    (
        "a TCP connection",
        "let s = TcpStream::connect(addr)?;",
        "forbidden",
    ),
    (
        "a datagram socket",
        "let u = UdpSocket::bind(addr)?;",
        "forbidden",
    ),
    (
        "a name lookup",
        "let a = host.to_socket_addrs()?;",
        "forbidden",
    ),
    (
        "an HTTP client crate",
        "let c = reqwest::blocking::Client::new();",
        "forbidden",
    ),
    (
        "WinHTTP",
        "let h = WinHttpOpen(agent, 0, none, none, 0);",
        "forbidden",
    ),
    (
        "Winsock by name, any case",
        "let m = LoadLibraryW(w!(\"WS2_32.dll\"));",
        "forbidden",
    ),
    (
        "Winsock linked by attribute",
        "#[link(name = \"ws2_32\")]",
        "forbidden",
    ),
    (
        "the networking module of windows-sys",
        "use windows_sys::Win32::Networking::WinSock::*;",
        "forbidden",
    ),
    (
        "the shell",
        "ShellExecuteW(0, verb, url, none, none, 1);",
        "forbidden",
    ),
    ("a browser crate", "webbrowser::open(url)?;", "forbidden"),
    (
        "Slint's opener from Rust",
        "slint::private_api::open_url(url, window);",
        "forbidden",
    ),
    (
        "the macOS HTTP client",
        "let s = NSURLSession::sharedSession();",
        "forbidden",
    ),
    (
        "the Linux opener, in a literal",
        "let c = run(\"xdg-open\", url);",
        "forbidden",
    ),
    (
        "the opener of the desktop portal",
        "call(\"org.freedesktop.portal.OpenURI\", \"OpenURI\", url)?;",
        "forbidden",
    ),
    (
        "the desktop's file manager, outside register 5",
        "call(\"org.freedesktop.FileManager1\", \"ShowItems\", uris)?;",
        "forbidden",
    ),
    (
        "a line that begins with a star",
        "*slot = TcpStream::connect(addr)?;",
        "forbidden",
    ),
    (
        "a name after an address in a literal",
        "let s = open_with(\"https://x\", TcpStream::connect)?;",
        "forbidden",
    ),
    (
        "a process",
        "Command::new(\"curl\").arg(url).spawn()?;",
        "unregistered",
    ),
    (
        "a process by its full path",
        "let c = std::process::Command::new(p);",
        "unregistered",
    ),
    (
        "a process through Windows",
        "CreateProcessW(app, line, none, none, 0, 0, none, none, si, pi);",
        "unregistered",
    ),
    (
        "a local socket",
        "let s = UnixStream::connect(path)?;",
        "unregistered",
    ),
    (
        "the X11 library's own connect",
        "let (c, screen) = RustConnection::connect(None)?;",
        "forbidden",
    ),
    (
        "the X11 library's stream",
        "let (s, peer) = DefaultStream::connect(&address)?;",
        "forbidden",
    ),
    (
        "the bus library's own address",
        "let c = Builder::address(address)?.build()?;",
        "forbidden",
    ),
    (
        "the session bus",
        "let c = Connection::session()?;",
        "forbidden",
    ),
    (
        "a TCP stream handed to the bus library",
        "let b = Builder::async_io_tcp_stream(stream);",
        "forbidden",
    ),
];

/// The same for a view.
const BAD_SLINT: &[(&str, &str, &str)] = &[
    (
        "the opener in a view",
        "clicked => { Platform.open-url(link); }",
        "forbidden",
    ),
    (
        "an address in a view",
        "source: @image-url(\"https://example.invalid/a.png\");",
        "forbidden",
    ),
];

/// Kinds of finding the scanner reports for one source, as a product file.
fn kinds(syntax: Syntax, source: &str, rel: &str) -> BTreeSet<&'static str> {
    findings(syntax, source, rel)
        .iter()
        .map(|(k, _, _)| *k)
        .collect()
}

#[test]
fn the_scanner_catches_every_shape_it_exists_to_catch() {
    let mut missed = Vec::new();
    let cases = BAD_RUST
        .iter()
        .map(|c| (Syntax::Rust, "crates/nkb-gui/src/live.rs", c))
        .chain(
            BAD_SLINT
                .iter()
                .map(|c| (Syntax::Slint, "crates/nkb-gui/ui/screens/palette.slint", c)),
        );
    for (syntax, rel, (label, source, want)) in cases {
        let seen = kinds(syntax, source, rel);
        if !seen.contains(want) {
            missed.push(format!("{label} -> saw {seen:?}, wanted {want}"));
        }
    }
    assert!(
        missed.is_empty(),
        "the scanner missed a shape it exists to catch. A guard that has only ever seen clean code \
         has been shown to run, not to look: {missed:?}"
    );
}

#[test]
fn ordinary_code_and_prose_raise_no_finding() {
    // The negative half of the same claim. A scanner that flagged everything
    // would satisfy the canary above and be useless, and every spelling below
    // stands in this workspace today.
    let rust = "\
        // The palette never opens a TcpStream, and ws2_32 is not linked.\n\
        /// See `Command::new` in the tests, never here.\n\
        /* A block comment naming std::net and ShellExecuteW. */\n\
        let command = live::Command::Pause;\n\
        let worker = std::thread::Builder::new().spawn(move || run())?;\n\
        std::process::exit(4);\n\
        let id = std::process::id();\n\
        let code = std::process::ExitCode::from(2);\n\
        let source = \"https://example.invalid/the-pack\";\n\
        let connected = window.is_connected();\n";
    let found = findings(Syntax::Rust, rust, "crates/nkb-gui/src/live.rs");
    assert!(
        found.is_empty(),
        "ordinary code and prose raised a finding: {found:?}"
    );

    let view = "\
        // A view never calls Platform.open-url, nor names https://example.invalid.\n\
        import { Zone } from \"../components.slint\";\n\
        export component Example inherits Rectangle { in property <string> link; }\n";
    let found = findings(
        Syntax::Slint,
        view,
        "crates/nkb-gui/ui/screens/example.slint",
    );
    assert!(
        found.is_empty(),
        "an ordinary view raised a finding: {found:?}"
    );
}

#[test]
fn a_registered_file_may_use_what_it_was_granted_and_nothing_more() {
    // The register is per file AND per kind, which is the half most easily got
    // wrong. The help test may start `nkb`, and still may not open a socket.
    let help = "crates/nkb-cli/tests/help_lists_every_command.rs";
    assert!(
        findings(Syntax::Rust, "let run = Command::new(nkb).output();", help).is_empty(),
        "the registered test was refused the process it was granted"
    );
    assert_eq!(
        kinds(Syntax::Rust, "let s = UnixStream::connect(path);", help),
        BTreeSet::from(["unregistered"]),
        "a file granted a process was also allowed a socket, which the register does not say"
    );
}

#[test]
fn a_refusing_file_is_excused_its_literals_and_nothing_else() {
    let guard = "crates/nkb-cli/tests/imports/mod.rs";
    assert!(
        findings(
            Syntax::Rust,
            "const REFUSED: &[&str] = &[\"ws2_32.dll\", \"ShellExecute\"];",
            guard
        )
        .is_empty(),
        "a refusing file was reported for the names it refuses"
    );
    assert_eq!(
        kinds(Syntax::Rust, "let s = TcpStream::connect(addr);", guard),
        BTreeSet::from(["forbidden"]),
        "a refusing file was excused its CODE as well as its literals"
    );
    // The excuse goes by the whole path. A file of the product that happens to
    // share this guard's name is read like any other.
    let namesake = "crates/nkb-gui/src/nothing_reaches_the_network.rs";
    assert_eq!(
        kinds(Syntax::Rust, "const A: &str = \"ws2_32.dll\";", namesake),
        BTreeSet::from(["forbidden"]),
        "a file was excused because of its name rather than its path"
    );
}

#[test]
fn a_finding_names_the_line_it_stands_on() {
    let source =
        "fn a() {}\nconst B: &str = \"\\\n  ws2_32.dll\";\nlet c = TcpStream::connect(d);\n";
    let lines: Vec<usize> = findings(Syntax::Rust, source, "crates/nkb-gui/src/live.rs")
        .iter()
        .map(|(_, _, line)| *line)
        .collect();
    assert_eq!(
        lines,
        [4, 3],
        "a finding points at the wrong line: {lines:?}"
    );
}

#[test]
fn the_helpers_of_n2_n3_and_n4_see_what_they_exist_to_see() {
    assert_eq!(
        grants_outside_tests(
            ["crates/nkb-cli/tests/a.rs", "crates/nkb-gui/src/live.rs"].into_iter()
        ),
        ["crates/nkb-gui/src/live.rs"],
        "N2 did not tell a test from a file of the product"
    );

    let deny = "deny = [\n    { crate = \"slint\", wrappers = [\"nkb-gui\"] },\n    \
                # { crate = \"commented\" },\n    { crate = \"hyper\", reason = \"x\" },\n]\n";
    assert_eq!(
        absolute_bans(deny),
        ["hyper"],
        "N3 read the wrong entries of deny.toml"
    );
    let lock = "[[package]]\nname = \"hyper\"\nversion = \"1.0.0\"\n";
    assert!(
        locked_names(lock).contains("hyper"),
        "N3 did not read a lock file entry"
    );

    let manifest = "features = [\n    \"Win32_Foundation\",\n    \"Win32_Networking_WinSock\",\n]\n\
                    # \"Win32_Web\" is not here on purpose\n";
    assert_eq!(
        network_features(manifest),
        ["\"Win32_Networking_WinSock\","],
        "N4 missed a networking feature, or read one in a comment"
    );
}

#[test]
fn the_staleness_check_sees_a_dead_entry() {
    // Every registered file gone: every entry is stale.
    let gone = stale_entries(&|_| None);
    assert_eq!(
        gone.len(),
        ALLOWED.len() + REFUSING.len(),
        "a missing file was not reported: {gone:?}"
    );
    // Every registered file present but empty: still every entry is stale.
    let empty = stale_entries(&|_| Some(String::new()));
    assert_eq!(
        empty.len(),
        ALLOWED.len() + REFUSING.len(),
        "an empty file was not reported: {empty:?}"
    );
}
