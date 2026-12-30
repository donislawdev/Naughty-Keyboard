# Security Policy

## Supported versions

Naughty Keyboard is in early development, with a single line of development, and security fixes are
made against the `main` branch. Please confirm you can reproduce a problem on the latest release, or on
`main`, before reporting it.

The supported versions are the **latest release** and `main`. The release before it stops being
supported the day a new one is published: no security updates, no backports, no patched builds. There
is no long-term support line, so the upgrade path for a security fix is always to move to the newest
release.

## Reporting a vulnerability

**Please do not open a public issue for security problems.**

Use GitHub's private vulnerability reporting: open the
[Security tab](https://github.com/donislawdev/Naughty-Keyboard/security/advisories/new)
of this repository and choose **Report a vulnerability**. That keeps the report private until a
fix is available.

Please include:

- the version (`nkb --version` prints it, and a report block from the palette has it on its
  `Tool:` line) and your operating system,
- whether you used the palette (`nkb-gui`), the command line (`nkb`) or the browser extension, and in
  which browser,
- a clear description and the smallest steps to reproduce, ideally one command line or one pack
  file,
- the impact you believe it has.

You can expect an initial response within 14 days or fewer. Once a fix is ready it ships on
`main`, and in the next release once there is one, and the advisory is published crediting the
reporter unless you prefer to stay anonymous.

## What this tool does, and what that means for scope

**Naughty Keyboard types text into the window you are looking at. That is the product, not a
vulnerability.** Everything below follows from that sentence, so it is worth reading before writing
a report.

On Windows, macOS and Linux the tool sends a value to the window that has the keyboard focus, the way
a keyboard does or, under Wayland, the way an input method does, and reads a very little about that
window first so it can say where the value went. A report
saying "this program sends keystrokes into other programs" describes the feature rather than a
defect. What is in scope is the tool doing that to a window **you did not choose**, sending keys it
says it never sends, or reading more than it says it reads.

Each property below is a promise this project makes, and most are held by a test in the repository
that fails the build when the promise is broken. Those tests are text scans, and each one says in its
own header what it cannot see.

**It does not read what a window shows.** Before a send it reads the kind of control that holds the
keyboard focus, from a closed list of properties, the file name of the program that owns the window
and never its title, and one number: whether that program runs with higher privileges than the tool
does. It reads no title, no text and no value of a control, and it does not watch which window
comes to the front. The tests `field_reads_only_kinds` and `program_reads_only_its_name` in `nkb-sys`
hold those reads to a list, so a new one fails the build until somebody edits the list on purpose.
On macOS and Linux it reads the kind of control that holds the keyboard focus through the
accessibility interface of the system, from a closed list, and never a title, a text or a value. The
tests `ax_reads_only_kinds` and `atspi_reads_only_kinds` in `nkb-sys` hold those reads to a list in the
same way.

**It sends no key other than the characters of the value.** The one exception is clearing the line
first, with Home, Shift+End and Delete, which the palette does by default and `nkb send` does only
with `--clear`. The test `keystrokes_have_named_doors` fails if a call that sends keys appears
anywhere except in the places it names. Under Wayland those three keys go through the desktop's
remote-desktop portal, so the desktop asks once, in a window of its own, whether this program may
press keys. The answer is kept in a small file in your state folder, and the session with the portal
is open only while a line is cleared.

**It refuses to type where the keys would be lost or misread.** A window running with higher
privileges than the tool would drop the keystrokes without a word, and the tool asks before it
sends, so for such a window clipboard mode is the way in. `nkb send` also refuses while Ctrl, Alt,
Shift or Win is held down, so the value is not turned into shortcuts, and refuses when the focus is
on a button, a link or a list item. Where it cannot tell what has the focus, it sends, and says so
in its help.

**It writes to the clipboard in three places and reads it in one.** Copying the report block,
clipboard mode and the palette's Copy buttons write to it, and a box of the Tools window reads it when
you paste into that box, each after a press or a click of yours. It never pastes into another program
for you. The test `clipboard_has_named_doors` names the places. The system's
folder window, which the Pack folders window opens on Windows and macOS, has a path box of its own that
copies and pastes when you press the keys for that in it, as it does in any program.

**It installs no keyboard hook.** Its shortcuts are registered with the system's hotkey call, with a
key grab on X11 and with the desktop's global shortcuts portal under Wayland, and each tells it only
that one of its own chords was pressed. Around a send it asks the system whether Ctrl, Alt, Shift,
Win and Escape are down, and whether the keys it has just sent arrived, and nothing else about the
keyboard. Under Wayland one thing is different. To hand text to a field, the tool makes a small input
method engine of its own the active one for the length of the send, because that is how the desktop
takes text for a field. Every key you type meanwhile passes through it and goes back to the
application unchanged, with two exceptions: Escape, which stops the send and is taken, and, while a
line is cleared, the one key the tool has just sent, which is taken if a modifier is held. The
engine exists only while the program does. If a send is killed, the desktop is left without an
engine, and you switch input source once.

**It asks for no administrator rights.** The executables carry no manifest that requests them, and
the tool does not raise its own privileges.

**`unsafe` code lives in one package.** The workspace forbids it, and `nkb-sys`, the package that
calls the operating system, is the only one where it compiles. The test `unsafe_lives_here_only`
fails if another package gains the right.

**A pack is loaded whole or not at all.** A pack file is checked first and refused on any error
before it is parsed, through one place in the code, held there by the test `one_way_into_a_pack`.
The format also bounds what a file can ask for, including a generated value, whose size is its unit
times its repeat count, so a small file cannot describe an enormous one (rules E024 and E026 of
`nkb lint`).

**It makes no connection off the machine.** No telemetry, no update check, nothing downloaded
while it runs. The test `nothing_reaches_the_network` reads the source of every package and view,
and fails on a socket, a name lookup, an HTTP client, a call that hands an address to the shell or
the browser, or a crate in `Cargo.lock` that `deny.toml` bans as a network client. One such call is
granted by name: the GitHub and Donate links in the palette's header hand your browser one of two
fixed addresses, `https://github.com/donislawdev/Naughty-Keyboard` or
`https://donislawdev.com/support/`, when you click one, and the test refuses any other address in
that file and the same call anywhere else. The browser makes that connection, not the tool. Open and
Create and open in the Pack folders window start your file manager on that folder - Explorer from the
Windows folder, Finder, or the desktop's file manager over the session bus - each from one file the test
names. The system's folder window on Windows and macOS runs inside the palette and loads the add-ons
other programs give the file browser, which may make connections of their own while it is open. The test
`links_nothing_off_the_machine` reads the import table of both built programs, and fails if either
links a network library, or a call that starts a program or opens a socket, beyond what its
register names with a reason. One connection on Linux is not this project's to choose: the palette's
toolkit talks to the X server and the D-Bus session bus that your desktop names in its environment,
which are sockets on this machine unless the desktop was set up to reach them over a network. The
programs' own connections to the X server, the session bus, the IBus daemon and the accessibility bus
are made only to a socket file on this machine, and an address that names a network one is refused.

**It writes only where it says.** The palette's settings go in `settings.toml` in your
configuration folder, written through a temporary file, and through the link if the file is a
symbolic link. `nkb new-pack` writes one file in the current folder and never over an existing one.
`nkb fmt` rewrites only the file it is given, and refuses and writes nothing if the change would
alter a value. Under Wayland the palette also keeps the portal's permission in a small file in your
state folder, and writes the desktop entry that a desktop wants before it offers shortcuts to a
program only after you click the button for it. The other button takes it away. The Pack folders
window writes or removes `team-folder` in `settings.toml` when you choose a team folder or stop using it,
and creates your own `packs` folder when you click Create and open. The Settings window writes your
language and the switch for AI assistants to the same file, and `nkb mcp allow` and `nkb mcp deny` write
that switch. When the palette closes, it adds to that file how many values it typed and on how many days,
until it has asked once whether you want to support the project.

**An assistant app gets the built-in packs and nothing of yours.** `nkb mcp` answers an AI assistant app
over standard input and output, and listens on no port. It gives out nothing until the person allows it,
with `nkb mcp allow` or in the Settings window, and a settings file that cannot be read means no. It writes no file, opens no file the assistant
names, and offers no way to type into a window or to touch the clipboard, so a text the assistant reads
somewhere cannot make this tool act for whoever wrote it. The packs of your own folder and of your team are
not offered. A text you ask the assistant to inspect reaches this tool from the assistant, which has
already sent it to its provider. The test `every_command_has_a_tool_for_an_assistant_or_a_reason_why_not`
names what each command gives an assistant, and why `send` gives nothing. In scope is a message that
makes the server write, open or reach anything, or that stops it.

### The browser extension

The extension for Chrome, Edge and Firefox does the same inside a web page: it types a value into the
field you are in, in the page in front, when you press one of its shortcuts there, or into every field of
the form you are in, when you click **Check the form** in its panel. Its promise, in the words the README
and the website use:

> The extension reads only the field you are typing into, or, when you click Check the form, the fields
> of that form, and only when you press one of its shortcuts or click its panel: what the page declares
> about a field (its kind, its limits, its label), what the field holds just before and after a value
> goes in, and what the page then says about it. Where the field is in no form, Check the form takes the
> fields you can see on the page. What the fields held before the check stays in that page, so that Put
> back can type it again. It never reads any other field, the text of the page, cookies, or the address
> past its path, and it never reads what a password field holds. Nothing it reads leaves your browser:
> it connects to no server, and it writes to the clipboard only when you click Copy or ask for the
> report block.

Its Tools window works on the text you give it: what you type into its boxes or paste there. That text
stays in the panel's memory until the panel closes, and is written nowhere.

In scope is the extension typing into a page or a field you did not press its shortcut in or ask it to
check, reading more than that, reaching the network, or doing something because a page asked it to. While
it checks a form it stops the browser's submit event, so a form submitted that way during a check is in
scope too. A page that sends data with code of its own cannot be stopped, and the panel says so before
the check. What holds each part:

- **What it reads of a page.** The scripts it runs in a page may touch only the members of the page
  that `PAGE_MEMBERS` in `extension/build.py` lists, each group with its reason. The build reads those
  scripts and stops on any other member, and on every way to reach one the list cannot see. The address
  of the page goes into the report block cut to its origin and path, without a name, a password, a query
  or a fragment.
- **What it may do.** In Chrome and Edge it asks for `activeTab`, `scripting`, `storage`, `sidePanel`,
  `offscreen` and `clipboardWrite`, and in Firefox for `activeTab`, `scripting` and `storage`, with no
  access to any site of its own. The browser lets it into the page in front only after you press its
  shortcut there, and never into a frame from another site. The build stops on a manifest that asks for
  more, declares content scripts, lets other extensions or pages talk to it, or names an update address.
  In Firefox it declares that it collects no data.
- **No network.** Its own pages are under a content security policy that lets them load and reach only
  the extension's own files. The build stops on a script that names a way to send something over the
  network, or an address, and lets each script read files with `fetch` only as many times as it
  registers, each for the extension's own module.
- **Pages cannot steer it.** It takes messages only from its own pages: no page and no other extension
  can send it one, and its script in a page sends none.
- **The clipboard.** It writes the report block or one value when you ask. In Chrome and Edge a page of
  its own with no window does the writing, which is what the `offscreen` and `clipboardWrite` permissions
  are for. It asks for no permission to read the clipboard. A box of its Tools window gets the text you
  paste into it from the browser, with the paste, and the build stops on a script that would read the
  clipboard in any other way.
- **What it keeps.** Its settings, which are the pack, how a value meets the field and the values you
  chose last in "Find a value", and the packs you imported stay in the browser's storage for this
  extension until you remove it. The place in the pack, the value sent last, with its report block, which
  names the page and the field it went into, and the last check of a form, which names the page and its
  fields, are kept only until the browser closes. Importing a
  pack folder reads the pack files of the folder you pick, each checked by the rules of `nkb lint`.

The extension is built from the source each release publishes beside it, twice in two folders, and a
release whose two builds differ is refused. The check of the published release builds it again from
that source and compares the bytes.

### In scope

- A way to make the tool type into a window the user did not select.
- A way to make it send a key that is not a character of the value, or the clearing keys.
- A way around the refusals above, for example typing into a window with higher privileges than the
  tool, or while a modifier is held.
- A way to make it read more than it says: a window's title, its text, the value of a control, or
  which windows the user moves between.
- A pack file or a settings file that causes code execution, that makes the tool write outside its
  settings folder and the folder it was started in, or that makes the pack check use unbounded
  time or memory.
- A way to put something other than the value on the clipboard, or to put anything on it without a
  press or a click.
- A memory-safety problem in the `unsafe` code in `nkb-sys`.
- A way to make the tool open a network connection.

### Not in scope

- **Typing into the window in front.** That is the product.
- **Values that break your application.** Finding that is the point. The values in the packs are
  awkward on purpose. Most are values real users and real data produce, and a few, which the palette
  marks `offensive`, are classic checks for escaping or user names that forge log entries. None is an
  exploit for a known vulnerability. A
  bug they uncover belongs in your application's tracker.
- **Other programs reading the clipboard.** In clipboard mode a value sits on the clipboard until
  something replaces it, and any program running as you can read it. That is how the clipboard
  works, and the values are not secret.
- **What a user with administrator rights can do on their own machine.** The tool does not raise
  privileges, and it is not a sandbox.
- **Using the tool on systems you are not allowed to test.** That is a legal question rather than a
  vulnerability in this code. The welcome window and the README both say to use it only on systems
  you may test.
- **A problem in a dependency that the tool does not reach.** Please report that upstream.

## Verifying a download

A release is made in four steps, and nothing is published until a person reads the draft and publishes
it. A workflow builds the programs from the tag on runners GitHub hosts, runs them, builds the browser
extension from the source it publishes, and signs a statement of how they were built. The programs are then signed on the machines that hold the keys: the
Windows ones with a cryptographic card that cannot give its key away, and the macOS ones on a Mac,
where Apple notarises them. A second workflow fetches the signed archives back from the draft and signs a
statement of what they hold. When the release is published, a third downloads it the way a person
would and checks every one of the things below.

**What is signed.**

- **Windows.** `nkb.exe` and `nkb-gui.exe` carry an Authenticode signature with an RFC 3161 timestamp,
  so the signature stays valid after the certificate expires. The certificate is issued by Certum. The
  installer, `nkb-setup_VERSION_windows_amd64.msi`, is built from the signed programs on the same
  machine and signed with the same certificate, in the name of Naughty Keyboard, which Windows shows
  when it asks whether to let the installer make changes.
- **macOS.** `nkb.app` and `nkb-gui.app` are signed with an Apple Developer ID Application certificate,
  with the hardened runtime and a timestamp, and notarised by Apple. The ticket is stapled into the
  bundle, so macOS checks it without asking the network.
- **Linux.** The programs are not signed. The statement of how they were built answers for them.
- **The browser extension.** Its three files are not signed here either, and the same statement answers
  for them. The stores sign what they publish: Mozilla signs the Firefox one on Firefox Add-ons, and
  Firefox installs nothing else for good.

The SHA-256 fingerprints of both certificates are pinned in `.github/release/codesign.toml`. The signing
script refuses a file signed by any other certificate, and so does the check of the published release.
To compare a file with the pin yourself, in PowerShell 7
`(Get-AuthenticodeSignature .\nkb.exe).SignerCertificate.GetCertHashString('SHA256')`, and on macOS
`codesign -d --extract-certificates nkb.app` followed by `shasum -a 256 codesign0`.

**What every release carries for checking.** The four files whose names start with `verify-`:
`verify-SHA256SUMS.txt` with the SHA-256 of every archive and of the installer, the bill of materials in SPDX
(`.spdx.json`), the statement of how the unsigned build was made (`.provenance.sigstore.json`), and the
statement of what the signed archives hold (`.sbom.sigstore.json`). The two statements are Sigstore
bundles, so they can be checked offline.

**How to check.** The commands are under
[Checking a download](README.md#checking-a-download) in the README, each release page repeats them for
its version, and the check of the published release runs them word for word. The statement of how a
build was made describes only the files nothing signed, the Linux archives, the files of the browser
extension and the bill of materials, because signing changes the bytes of the others. That is why the commands for a signed archive ask for
the bill of materials with `--predicate-type`.

**A release is never replaced.** Releases in this repository are immutable, so a published file cannot
change and a release cannot be given a new file. A broken release is marked as a pre-release, which takes
it off the latest-release link, with a sentence at the top of its notes, and the fix comes in a new
release. The program is GPL-3.0-only, so the code that produced a release is the code at its tag.

**A test build is not a release.** Someone who reported a problem may be sent a link to a test build, to
try the fix before it is released: the programs of one commit, built by `.github/workflows/test-build.yml`
with the steps a release takes, once CI passed on that commit. Their archives carry `-test.` and a number
in the name. Nothing signs them and no statement is made about how they were built, so the checks above
do not apply to them, and they never appear on the release page. The links lead to the files of a
workflow run in this repository, need a GitHub account, and stop working after thirty days. The summary
of the run names the commit, and the code of the build is the code at that commit.

## Dependencies and automation

`Cargo.lock` is tracked on purpose, so the same tag builds to the same bytes. The direct
dependencies are pinned deliberately, and where one needs an argument about its licence, the argument
is written beside it in `Cargo.toml`. The workflows in `.github/workflows` start from a read-only token
and use no secret, so a pull request from a fork gets the same checks as one from the owner. The release
workflows give a job more only where that job needs it: signing a statement for the jobs that make one,
and writing to the releases for the jobs that open a draft or add a statement to it. None of those jobs
runs on a pull request, and the check of a published release only reads. The static
analysis (Semgrep) fetches its rules from the public registry. The scan itself runs on the CI machine,
sends no usage data and does not send the code anywhere.

OSV-Scanner checks `Cargo.lock` and the pinned Semgrep engine against the OSV database on every pull
request, after every push to `main` and every Monday. Any published advisory fails the check, unless
`osv-scanner.toml` names it with the reason it does not apply, and a release waits for the check to
pass on the commit it is built from. The runs on `main` also put what they find in this repository's
Security tab, under code scanning. To ask, the scanner sends the names and versions of the
dependencies to osv.dev, and nothing else.

## Code of conduct

Behaviour in this repository is covered by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
