# Naughty Keyboard 🫛 - type the values that break your forms, with one shortcut (desktop app + browser extension + MCP)
<p align="center">
  <b>Follow me:</b>
  &nbsp
  <a href="https://discord.gg/bDTu8HX"><img src="https://cdn.simpleicons.org/discord/5865F2" alt="Discord" height="26" align="absmiddle"></a>
  &nbsp
  <a href="https://facebook.com/donislawdev"><img src="https://cdn.simpleicons.org/facebook/0866FF" alt="Facebook" height="26" align="absmiddle"></a>
  &nbsp
  <a href="https://x.com/donislawdev"><picture><source media="(prefers-color-scheme: dark)" srcset="https://cdn.simpleicons.org/x/FFFFFF"><img src="https://cdn.simpleicons.org/x/000000" alt="X (Twitter)" height="26" align="absmiddle"></picture></a>
  &nbsp
  <a href="https://bsky.app/profile/donislawdev.bsky.social"><img src="https://cdn.simpleicons.org/bluesky/0285FF" alt="Bluesky" height="26" align="absmiddle"></a>
  &nbsp
 <a href="https://store.steampowered.com/developer/DonislawDev"><picture><source media="(prefers-color-scheme: dark)" srcset="https://cdn.simpleicons.org/steam/FFFFFF"><img src="https://cdn.simpleicons.org/steam/000000" alt="Steam" height="26" align="absmiddle"></picture></a>
</p>

[![License: GPLv3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)
![Platforms: Windows, macOS, Linux](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-0078D6)
![Status: early development](https://img.shields.io/badge/status-early%20development-orange)
[![CI](https://github.com/donislawdev/Naughty-Keyboard/actions/workflows/ci.yml/badge.svg)](https://github.com/donislawdev/Naughty-Keyboard/actions/workflows/ci.yml)
[![Website](https://img.shields.io/badge/website-naughtykeyboard.donislawdev.com-e4573f)](https://naughtykeyboard.donislawdev.com/)
[![Latest release](https://img.shields.io/github/v/release/donislawdev/Naughty-Keyboard?sort=semver)](https://github.com/donislawdev/Naughty-Keyboard/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/donislawdev/Naughty-Keyboard/total)](https://github.com/donislawdev/Naughty-Keyboard/releases)

<p align="center">
  <b>Testing in a browser? Naughty Keyboard is a browser extension too:</b><br><br>
  <a href="https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc"><img src="https://img.shields.io/badge/Add_to-Chrome-4285F4?style=for-the-badge&logo=googlechrome&logoColor=white" alt="Add the extension to Chrome"></a>
  <a href="https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb"><img src="https://img.shields.io/badge/Add_to-Edge-0078D7?style=for-the-badge" alt="Add the extension to Edge"></a>
  <a href="https://addons.mozilla.org/firefox/addon/naughty-keyboard/"><img src="https://img.shields.io/badge/Add_to-Firefox-E66000?style=for-the-badge&logo=firefoxbrowser&logoColor=white" alt="Add the extension to Firefox"></a>
</p>

**Naughty Keyboard** is a tool for testers and developers. One shortcut types the next awkward value
into the field in front of you: `null`, a trailing space, a zero-width space, `30.02.2026`, `=1+1`,
a name of 65 535 characters. Most of them are values real users and real data produce, and a few are
the classic checks for escaping, marked `offensive` in the palette. A form you only ever tried with
"John Smith" has never met them.

Every value comes with what it usually breaks and what a correct application does instead. When one of
them breaks something, one more shortcut copies a report block you can paste straight into a ticket.
A window, a command line and a browser extension, over one engine.

⭐ **If it found the bug your users would have found, leave a star.** That is how the next tester who
needs it finds out it exists.

**What it can do**

- **One shortcut, one value** - `Alt+Shift+N` (`Option+Command+N` on macOS, `Ctrl+Alt+N` on Linux)
  clears the line and types the next value of the current pack into whatever window has the keyboard.
  Previous and restart are one chord away, and every chord can be changed.
- **Values that explain themselves** - each one carries `breaks` (what it usually breaks, and why) and
  `expect` (what a correct application does). The pack file, `nkb show` and the report block all say so.
- **Invisible characters made visible** - the palette draws one as a marker, `␣`, instead of showing
  nothing, and counts every value four ways: graphemes, code points, bytes and UTF-16 units.
- **Know where you are** - the palette shows the value that comes next and a counter of how far through
  the pack you are, and the value window searches the values of every pack at once.
- **A bug report in one chord** - `Alt+Shift+B` copies a block for the last value: which value, from
  which version of the pack, typed as what, how large, and whether all of it arrived. The value is
  written in a form someone else can type back, never as the marker the palette drew.
- **Never takes the keyboard** - the palette is a display driven by shortcuts and does not take focus,
  so the cursor never leaves the field you are testing.
- **Clipboard mode** - put values on the clipboard to paste yourself, for one window or for all of them.
- **Your own packs** - the values your own application keeps tripping over, one shortcut away. Put them
  in a short text file in your packs folder and they show up beside the built-in packs. Start from
  [a template](https://naughtykeyboard.donislawdev.com/docs/pack-templates/), `nkb lint` points at
  anything to fix, and a team can share its packs from a folder in its repository.
- **Made for scripts too** - `nkb emit` prints a pack as JSON, CSV or one value per line, escaped or
  raw, optionally as base64. Every command has exit codes you can branch on.
- **Values for your field's own limits** - give a length limit, a range of numbers or a range of dates
  and get the values just under, at and over each bound. For a length they come in letters, multi-byte
  characters and emoji, with a counterstring that shows where the field cut the text, or as whole email
  and web addresses. In the palette they are the **Generators** at the top of the value window, on the
  command line `nkb boundary --max-length 50`, `--max-number 100` or `--max-date 2026-12-31`.
- **See what is inside a text** - **Tools** in the palette and in the browser extension lists every
  character of a text you paste, also the invisible ones, with its code point and Unicode name, and says
  whether two texts that look the same are the same. On the command line it is `nkb tool`.
- **Online tools, nothing to install** - on the website you can
  [find and remove invisible characters](https://naughtykeyboard.donislawdev.com/tools/invisible-character-detector/),
  [count characters, words and bytes](https://naughtykeyboard.donislawdev.com/tools/character-counter/),
  [compare two texts that look the same](https://naughtykeyboard.donislawdev.com/tools/compare-two-texts/) and
  [make a text of an exact length](https://naughtykeyboard.donislawdev.com/guides/character-limit-test-text/).
  They run in your browser, and the text never leaves the page.
- **In the browser too** - an extension for Chrome, Edge and Firefox types the values into a field of a
  web page, on shortcuts with the palette's letters, and shows the pack in the browser's side panel. It
  reads that one field, so it fills in the field's own limits and says what the field kept of a
  value and what the page said about it. [More below](#the-browser-extension).
- **For your AI assistant too** - `nkb` is an MCP server, so Claude Code, VS Code, Codex and other assistant
  apps can take the values from it when they write your tests, each with what it breaks and what to assert.
  [How to add it](#with-an-ai-assistant).
- **Offline, free, no telemetry** - GPL-3.0, no account, and it opens no network connection.

<p align="center">
  <img src=".github/media/naughty.webp" width="860" alt="The palette beside Notepad, typing values of two packs into the document, then collapsed, and the value window opened to find another value.">
</p>

<p align="center">
  <img src=".github/media/naughty-star.gif" width="860" alt="The Star button on the page of this repository, clicked, turning into Starred.">
</p>

---

## Get it

> **Early development.** The pack format is not frozen yet: a later release may still change it, and its
> notes will say how. Every release, with its files, is on the
> [releases page](https://github.com/donislawdev/Naughty-Keyboard/releases).

Every release has six archives, one for each program and system. `nkb` is the command line and
`nkb-gui` the palette, and `VERSION` below stands for the version, such as `0.7.0`.

| System | Command line | Palette |
|---|---|---|
| Windows 10 or 11, x64 | `nkb_VERSION_windows_amd64.zip` | `nkb-gui_VERSION_windows_amd64.zip` |
| macOS 11 or newer, Apple silicon | `nkb_VERSION_macos_arm64.tar.gz` | `nkb-gui_VERSION_macos_arm64.tar.gz` |
| Linux x64 with glibc 2.35 or newer, such as Ubuntu 22.04 | `nkb_VERSION_linux_amd64.tar.gz` | `nkb-gui_VERSION_linux_amd64.tar.gz` |

An archive holds the program, `LICENSE`, this `README.md` and `THIRD-PARTY-NOTICES.txt`, which carries
the licence of everything compiled into the program. There is no folder around them, so unpack an
archive into a folder of its own. Nothing is installed and nothing else is needed.

- **Windows.** The programs are signed, with a timestamp, so Windows names the publisher. Run `nkb.exe`
  from a terminal, or start `nkb-gui.exe`.
- **macOS.** Each program is a bundle, `nkb.app` or `nkb-gui.app`, signed and notarised by Apple with the
  ticket stapled inside, and next to it is a link, so `./nkb` still works. Keep the bundle and the link
  together. A copy of the program taken out of its bundle is refused, because the signature covers the
  bundle.
- **Linux.** The programs are not signed, and the commands below say where they came from. The palette
  needs a desktop session, X11 or Wayland.

What each system needs before a program can type into another window is in
[Honest limits](#honest-limits).

**On Windows there is also an installer**, `nkb-setup_VERSION_windows_amd64.msi`, with both programs in
it. It asks for administrator rights, because it installs for every account on the machine: both programs
into `C:\Program Files\Naughty Keyboard`, the palette into the Start menu as Naughty Keyboard, and that
folder onto the system `PATH`, so `nkb` works in every new terminal and for a build agent that runs as a
service. It is signed like the programs. A newer version installs over an older one, and nothing that is
running is closed: the old copy is removed at the next restart. Uninstalling it from Settings, Apps,
removes all of that and leaves your settings, which the palette keeps in `%APPDATA%\Naughty Keyboard`. A
release candidate has no installer, because Windows Installer would take its version for the release
itself.

### The browser extension

Install it from your browser's own store, and the browser keeps it up to date:

- [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), for Chrome 150 or newer
- [Microsoft Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb)
- [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/naughty-keyboard/), for Firefox 153 or newer

It needs nothing outside the browser: the catalogue and the rules come with it. A new version reaches a
store after the store has reviewed it, so a store can be a version behind the newest release. Every
release also carries the extension, in three files:

| File | What it is |
|---|---|
| `nkb-extension_VERSION_chrome.zip` | the extension for Chrome 150 or newer and for Microsoft Edge |
| `nkb-extension_VERSION_firefox.zip` | the extension for Firefox 153 or newer |
| `nkb-extension_VERSION_source.tar.gz` | the source both are built from, with the commands that build them again |

To install it from the files of a release:

- **Chrome and Edge.** Unpack the zip into a folder of its own, open `chrome://extensions` (in Edge
  `edge://extensions`), switch on developer mode and choose **Load unpacked** with that folder.
- **Firefox.** Firefox installs only extensions Mozilla has signed, so the file loads as a temporary
  add-on, which Firefox removes when it closes: open `about:debugging`, choose **This Firefox**, then
  **Load Temporary Add-on**, and pick the zip.

Its shortcuts have the palette's letters, `Alt+Shift+N` for the next value on Windows and Linux and
`Control+Shift+N` on macOS. Chrome and Edge on Windows and Linux may leave some of those keys unset,
because they are the browser's own there. The list of shortcuts in the side panel then says
**Not set** beside them, and **Set shortcuts** under it opens the browser's page where you set them
once. In Firefox on Windows and Linux some letters with `Alt+Shift` open Firefox's own menus, and
which ones depends on its language. Where a menu has the letter, the extension takes another key when
it is installed or updated: in Polish `Alt+Shift+Period` types the next value. The list in the side
panel always shows the keys you have. In Firefox on macOS a text field acts on `Control+Shift` itself,
so there the extension takes the palette's own keys, `Option+Command+N` and the rest.

**Check the form** in the side panel types one test value into every field of a form and lists what each
one kept, what the browser's own check says and what the page said. Submitting the form is blocked meanwhile,
and **Put back** types back what the fields held.

What it reads, in the words it is held to:

> The extension reads only the field you are typing into, or, when you click Check the form, the fields
> of that form, and only when you press one of its shortcuts or click its panel: what the page declares
> about a field (its kind, its limits, its label), what the field holds just before and after a value
> goes in, and what the page then says about it. Where the field is in no form, Check the form takes the
> fields you can see on the page. What the fields held before the check stays in that page, so that Put
> back can type it again. It never reads any other field, the text of the page, cookies, or the address
> past its path, and it never reads what a password field holds. Nothing it reads leaves your browser:
> it connects to no server, and it writes to the clipboard only when you click Copy or ask for the
> report block.

Its Tools window works on the text you give it: what you type into its boxes or paste there. The browser
hands a pasted text over with the paste, and the extension has no way to read the clipboard by itself.

What it keeps, and where, is on the
[privacy page](https://naughtykeyboard.donislawdev.com/privacy/).

### Checking a download

The four files whose names start with `verify-` are for checking a download, and they sit together at the
end of the list. `verify-SHA256SUMS.txt` holds the SHA-256 of every archive. The two `.sigstore.json` files
are statements signed when the release was made, and the [GitHub CLI](https://cli.github.com/) checks
them. Put the version in place of `VERSION` and the name of your archive in place of the example one:

<!-- verify-commands -->
```
gh release verify-asset vVERSION nkb-gui_VERSION_windows_amd64.zip -R donislawdev/Naughty-Keyboard
gh attestation verify nkb-gui_VERSION_windows_amd64.zip -R donislawdev/Naughty-Keyboard --predicate-type https://spdx.dev/Document/v2.3
gh attestation verify nkb-gui_VERSION_windows_amd64.zip -R donislawdev/Naughty-Keyboard --predicate-type https://spdx.dev/Document/v2.3 --bundle verify-naughty-keyboard_VERSION.sbom.sigstore.json
gh attestation verify nkb_VERSION_linux_amd64.tar.gz -R donislawdev/Naughty-Keyboard
gh attestation verify nkb_VERSION_linux_amd64.tar.gz -R donislawdev/Naughty-Keyboard --bundle verify-naughty-keyboard_VERSION.provenance.sigstore.json
```
<!-- /verify-commands -->

- **The first** asks GitHub whether the file is one this release published. It works for every file of a
  release, because a published release here cannot change.
- **The next two** check the statement of what an archive holds, which is the bill of materials
  `verify-naughty-keyboard_VERSION.spdx.json`. They work for the six archives of the programs and the two
  of the extension, the first through GitHub and the second offline, with nothing but the file next to it. Both need `--predicate-type`: without it
  `gh` asks for a statement of how the file was built, a signed archive has none, and the answer "no
  attestation found" looks like a broken release.
- **The last two** check how an archive was built: by which workflow, from which commit, on which
  runner. They work for the files nothing signed: the two Linux archives, the three files of the
  extension and the bill of materials. A
  Windows or macOS archive was signed after the build, on the machine that holds the key, so its bytes
  are not the bytes the build made, and its signature answers for it instead: `Get-AuthenticodeSignature`
  on Windows, and `spctl -a -vv` and `xcrun stapler validate` on the bundle on macOS.

[SECURITY.md](SECURITY.md#verifying-a-download) says what is signed, with which certificate, and why.

### Building from source

You need [Rust](https://rustup.rs/) 1.98 or newer.

```
git clone https://github.com/donislawdev/Naughty-Keyboard
cd Naughty-Keyboard
cargo build --release -p nkb-cli    # the command line: target/release/nkb
cargo build --release -p nkb-gui    # the palette: target/release/nkb-gui
```

Run the whole test suite with `cargo test --workspace`. Every pull request runs it on Windows, Linux
and macOS, together with Clippy, a check of the dependencies' licences and advisories, a scan of the
lock files with OSV-Scanner that fails on any published advisory, a static analysis with Semgrep that
fails on any finding of severity error or higher, and a release build of `nkb` that is run against the
shipped packs. It also builds the browser extension and tries it in Chrome and Firefox: how to build
it yourself is in [extension/README.md](extension/README.md). What no automated run can see is the
palette on a real desktop: taking the keyboard, and a value arriving in somebody else's field.

The first start of `nkb-gui` opens a welcome window with a box to try the first value in, so the first
value does not land in somebody else's application. Closing it opens the palette and is remembered.

---

## Two minutes with it

### In the palette

<!--
  PICTURE 2 - a screenshot of the palette. Show the pack in the header with its counter, the
  Next band, the folded Last sent row, the two switches and the footer with the keys.
  Take it on a plain background so the window reads on its own.
-->

1. Start `nkb-gui`. The welcome window has a box to try the first value in.
2. Click the field you want to test, in any application.
3. Press `Alt+Shift+N`. The next value of the pack is typed into the field.
4. Look at what the application did with it, then press `Alt+Shift+N` for the next value. When one
   breaks something, `Alt+Shift+B` copies a report block for the ticket.

The palette never takes the focus, so the cursor stays in the field the whole time. These are the
chords that work today:

| Chord | What it does |
|---|---|
| `Alt+Shift+N` | Clear the line, then type the next value |
| `Alt+Shift+P` | Type the previous value |
| `Alt+Shift+R` | Type the last value again, the counter stays where it is |
| `Alt+Shift+0` | Go back to the first value of the pack |
| `Alt+Shift+B` | Copy the report block for the last value |
| `Alt+Shift+Space` | Open the value window, to find a value or change the pack |
| `Alt+Shift+H` | Collapse the palette to its header, or expand it again. A minimized palette comes back |

The table gives the Windows chords. On macOS the pair is `Option+Command` in place of `Alt+Shift`, and
Find a value is `Option+Command+F`. On Linux the pair is `Ctrl+Alt`, and under Wayland the desktop decides
which keys a shortcut gets, so the palette names the keys the desktop gave.

Three more chords are registered and do nothing yet, and the shortcuts window marks them as not
available yet: marking the last result as works, a problem or suspect, `Alt+Shift+1`, `2` and `3`.

Every chord can be changed in the shortcuts window, or in `settings.toml` under `[shortcuts]`:

```toml
[shortcuts]
next-value = "Ctrl+Alt+Win+N"
```

The file is `%APPDATA%\Naughty Keyboard\settings.toml` on Windows,
`~/Library/Application Support/Naughty Keyboard/settings.toml` on macOS and
`~/.config/naughty-keyboard/settings.toml` on Linux. The palette's own settings sit beside it under
`[palette]`, for example `clearing = "none"` to stop it clearing the line first.

<!--
  PICTURE 3 - the pack window: the search box and the tree of packs with their values.
  PICTURE 4 - a report block pasted into a ticket, so the reader sees what they would get.
-->

### From the command line

List what there is, with the full list under [What is in the packs](#what-is-in-the-packs):

```console
$ nkb packs
whitespace                12 values  Whitespace
unicode-text              12 values  Unicode and text
length-bombs              12 values  Length bombs
...

30 of 30 packs loaded, 384 values.
```

Read one in full. Values are printed escaped, because a value made of characters nobody can see has
no other readable form:

```console
$ nkb show whitespace
whitespace - Whitespace
Characters that take up space, or claim to, and are impossible to see in a form.
version 1.0, updated 2026-09-07, CC-BY-4.0, fields: any

  trailing-space
    Trailing space
    value    Kowalski\u0020
    size     9 code points, 9 bytes
    breaks   Login and e-mail comparisons differ between browser and server; the account is created but cannot be found.
    expect   Trimmed everywhere or preserved everywhere - never one on sign-up and the other on sign-in.
```

Take the values into a script or a test file. The account of what came out goes to standard error, so
a redirected file holds values and nothing else:

```console
$ nkb emit magic-values --format lines > magic-values.txt
nkb emit: 12 values, 47 code points, 47 bytes
$ head -4 magic-values.txt
no
null
true
NaN
```

Make the values for a limit a specification states. Fifty of a two-byte letter are fifty characters
and a hundred bytes, so a field that cuts them counts bytes. Asked again in bytes, the value one over
the limit is cut through its last letter:

```console
$ nkb boundary --max-length 50 --format lines > limit-50.txt
nkb boundary: 19 values, 1500 code points, 4350 bytes
$ nkb boundary --max-length 50 --unit bytes --format csv
```

Or for a range of numbers or dates. You get the values at each bound and just outside it, and one
number or day written in other ways, such as `1e2` for 100:

```console
$ nkb boundary --min-number 1 --max-number 100 --format csv
$ nkb boundary --min-date 2026-01-01 --max-date 2026-12-31 --date-format dotted --format lines
```

Type one value into the focused field. You get three seconds to click the field:

```console
$ nkb send magic-values --index 2 --delay 3
```

Or one of the values for a limit, by its place in the order `nkb boundary` prints them. The tenth for
50 bytes is one letter a and twenty-five two-byte letters, one byte over:

```console
$ nkb send --max-length 50 --unit bytes --index 10
```

Add `--clear` to clear the current line first, which the palette does by default. `send` refuses rather
than guess. It types nothing while Ctrl, Alt, Shift or Win is held, nothing into a window running with
higher privileges than itself, and nothing when the keyboard focus is on a button, a link or a list
item, and it stops at once on Escape. Each of those ends with exit code 4.

Check a pack file you wrote. It reports everything in one pass:

```console
$ nkb new-pack my-pack
Wrote my-pack.toml.
$ nkb lint my-pack.toml
0 errors, 0 warnings.
Checked 43 of 49 rules, 1 of them only in part. 5 not checked - run `nkb lint --explain` to see which and why.
```

<!--
  PICTURE 5 - optional. A short GIF of the command line: nkb emit into a file, then nkb lint
  failing on a pack with a value that has no `breaks`.
-->

<details>
<summary><strong>Table of contents</strong></summary>

- [Why this exists](#why-this-exists)
- [What is in the packs](#what-is-in-the-packs)
- [Honest limits](#honest-limits)
- [This is not an attack tool](#this-is-not-an-attack-tool)
- [Questions](#questions)
- [How it is built](#how-it-is-built)
- [Contributing](#contributing)
- [Licence](#licence)

</details>

---

### With an AI assistant

An assistant that writes your tests can take its values from the packs instead of making them up. Each
one comes with what it usually breaks and what a correct application does, and a character nobody can
see comes as an escape, so it survives the way into your code. It is in versions newer than 0.7.0.

Assistants get nothing until you allow it. Run `nkb mcp allow` once, or use the switch in the palette's
settings, behind the gear. `nkb mcp deny` turns it off again.

`nkb mcp config` lists the apps it knows. With the name of one it prints what to add there, and changes
nothing itself:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

Then ask as you would ask a person: "Write tests for the e-mail field of the sign-up form. Take the values
from Naughty Keyboard." The assistant can also get the values at a limit, look for hidden characters in a
text and say why two texts are not equal.

The app starts `nkb` on your computer and talks to it over MCP, the Model Context Protocol. `nkb` opens no
network connection, writes nothing, opens no file the assistant names, never types into a window and never
touches the clipboard. The assistant gets the built-in packs only, not your own. What you say to an
assistant goes to its provider, as always. The website has
[the whole list of what it can ask](https://naughtykeyboard.donislawdev.com/docs/ai-assistants/).

## Why this exists

A form is tried with "John Smith", a date that exists and a number that fits. Then it meets real
data. Somebody pastes a name with a space on the end. Somebody's country is Norway, and its code is
`NO`. An export is opened in a spreadsheet. The bug reports come from users, one at a time, long after
the code was written.

The values that cause them are not secret and not clever. They are a short, stable list, and nobody
types them in because typing them is tedious and nobody remembers all of them. Each one below is a real
value from the built-in packs, with what the pack says it does:

| Value | What it does |
|---|---|
| `Kowalski` and a trailing space | Login and e-mail comparisons differ between browser and server, so the account is created but cannot be found |
| `=1+1` | A spreadsheet treats it as a formula, and the exported file shows a computed result instead of the data |
| `no` | YAML 1.1 and several config parsers read it as boolean false, and `NO` is also the country code for Norway |
| `30.02.2026` | Naive parsers roll it over to the second of March instead of refusing it |
| a single zero-width space | A field that looks empty but is not, so required-field validation passes |
| 128 characters that are 256 bytes | A field limited in bytes rejects a value the interface said was fine |
| `007` | Codes lose their leading zeros the moment a spreadsheet treats the column as numeric |
| 65 535 characters | The limit of the most common text column type, where crossing it usually produces a raw database error |

Naughty Keyboard puts them one chord away, in a fixed order, so testing them becomes a minute and not
a project.

---

## What is in the packs

Thirty packs, 384 values, all built in. Every value says what it breaks and what a correct application
does.

| Pack | Values | What it holds |
|---|---|---|
| `whitespace` | 12 | Characters that take up space, or claim to, and are impossible to see in a form |
| `unicode-text` | 12 | Characters that look innocent and break counting, comparison and display |
| `length-bombs` | 12 | Values sized against common limits and against the gap between a character and a byte |
| `magic-values` | 12 | Words a human reads as text and a parser reads as a boolean, an absent value or a number |
| `numbers-extreme` | 12 | Numbers at the edges of their types, in foreign notations, and where precision runs out |
| `dates-impossible` | 12 | Dates that do not exist, that are ambiguous, or that are written differently than the field assumes |
| `export-breakers` | 12 | Values that pass validation and break only in the exported file |
| `locale-pl` | 6 | Polish identifiers, formats and characters that global commercial products do not handle |
| `filenames-paths` | 28 | Names that a file system, an archive or a server rejects, alters, or reads differently than the user meant |
| `look-alike-pairs` | 12 | Pairs of values that are identical on screen and different in storage, five pairs among them |
| `emoji-complex` | 12 | Characters beyond the basic plane and composed sequences that break counting and truncation |
| `encoding-mojibake` | 11 | Text that went through the wrong encoding and never came back |
| `pasted-from-word` | 12 | Characters that arrive with text copied out of a word processor or a web page |
| `emails-urls` | 12 | Addresses that are formally valid but extreme, and ones that only look valid |
| `names-identity` | 12 | Names that break assumptions about what a "normal" name looks like |
| `time-zones` | 12 | Hours that do not exist, happen twice, or are written without a zone |
| `currency-separators` | 12 | Amounts written the way people and spreadsheets write them, and where precision ends |
| `pseudolocalization` | 10 | The standard internationalisation-testing technique, reduced to values you can paste into a field |
| `json-payloads` | 12 | JSON request bodies that parsers and databases read differently. Rename the example fields to those of your API |
| `injections` | 11 | Classic checks for escaping: a quote, a tag, a template expression and a path. The palette marks it `offensive` |
| `passwords` | 17 | Passwords that registration and login read differently: cut after 72 bytes, trimmed, unnormalised or miscounted, four pairs among them |
| `search-queries` | 17 | Queries that a search box reads as wildcards, query syntax or a broken address instead of the text the user typed, one pair among them |
| `digits-non-latin` | 11 | Digits from other scripts that pass a check for digits and then break the code that reads the number |
| `case-folding` | 14 | Pairs of names that one case-insensitive comparison calls equal and another calls different, seven pairs among them |
| `sorting-order` | 13 | Names that land in different places when a list is sorted by character codes, by language or by number |
| `versions` | 14 | Version numbers put in the wrong order, refused or quietly changed by text sorts, libraries and databases, three pairs among them |
| `usernames` | 14 | User names that take over a route, a role or a subdomain, or that pass for another user |
| `scunthorpe` | 13 | Real place names, surnames and words that a profanity filter blocks for a few letters inside |
| `range-pairs` | 16 | From and to values that a range check reads in the wrong order, in the wrong format or as equal, seven pairs among them |
| `log-forging` | 9 | User names with line breaks and terminal codes that add made-up log entries or hide real ones. The palette marks it `offensive` |

A value too long to store is kept as a recipe and written out when it is sent, so `length-bombs` can
hold 100 000 characters in a few lines. A date that has to stay ahead is kept as a rule the same way,
so `time-zones` always types the next change of the clocks rather than one that has passed.

### Packs of your own and of your team

Packs come from three places, read in this order:

1. The ones built in.
2. A team folder - a folder of pack files your team keeps, for example in the repository of the
   application you test.
3. Your own folder, `packs` beside the settings file:
   - Windows: `%APPDATA%\Naughty Keyboard\packs`
   - macOS: `~/Library/Application Support/Naughty Keyboard/packs`
   - Linux: `~/.config/naughty-keyboard/packs` (or under `$XDG_CONFIG_HOME`)

A pack is a file named after its identifier, such as `checkout-fields.toml`, straight in the folder.
A pack in a later place is used instead of one of the same name in an earlier place, and the value
window, `nkb packs`, `nkb show` and the report block all say where a pack came from. A pack that has
errors is not loaded, and the built-in pack it would replace is not loaded in its place either - you
learn that your pack is broken rather than quietly get another one.

In the palette, **Add your own packs** in the list of the value window, or **Pack folders** in its
header, opens a window with both folders: where each one is, how many packs it holds and how many of
them are used instead of another pack.
**Choose folder** sets the team folder in your system's folder window, or you can drop a folder on the
window instead. **Stop using** forgets the team folder, **Open** shows a folder in your file manager, and
**Create and open** makes your own folder the first time. The window keeps the team folder as one line
in `settings.toml`, a full path, which you can also write by hand:

```toml
[packs]
team-folder = 'C:\work\shop\qa-packs'
```

On the command line, and in a pipeline that has no settings file, `--team-folder` names it for one run:

```
nkb emit checkout-fields --team-folder qa-packs --format json > fields.json
```

A folder is read again each time the value window opens and each time a pack is chosen, so a fixed pack
file shows without a restart. A team folder on a share that stops answering is skipped after two seconds
and said, and the built-in and own packs keep working.

The website has [a step-by-step guide to writing a pack](https://naughtykeyboard.donislawdev.com/docs/write-a-pack/),
with every field, the common errors `nkb lint` reports, and
[templates to download](https://naughtykeyboard.donislawdev.com/docs/pack-templates/) and change.

---

## Honest limits

This section is here on purpose. A tool that quietly does less than it seems to is worse than one that
says so.

- **Typing into other windows needs something from each system.** Windows needs nothing. On macOS the
  program that types, `nkb` run from a terminal or the palette, needs the Accessibility permission.
  Without it `nkb send` says what to turn on, sends nothing and exits with code 4, and the palette puts
  values on the clipboard. On Linux under X11 it needs a local display. Under Wayland it needs an IBus
  daemon to type through, and `--clear` and the palette's shortcuts need the desktop's permission, which
  the desktop asks for in a window of its own the first time. Where a system has no way, `nkb send`
  says so and exits with code 4, and a value reaches a field through the clipboard, with the palette's
  Copy buttons and its clipboard switch. The command line and the pack tools, `packs`, `show`, `emit`,
  `boundary`, `lint`, `fmt` and `new-pack`, do not touch the system and work everywhere.
- **Linux was measured on one system.** That is Ubuntu 26.04: GNOME 50 on Wayland, and X11 with openbox
  and xfwm4. KDE and other desktops are untested. Under Wayland `nkb send` hands the text to the input
  method and cannot tell whether a field had the focus. A program that reads keys through an input method
  under X11, such as xterm with IBus, can lose the end of a long run of characters the keyboard layout
  lacks. Under Wayland such a program, which runs through XWayland, can also drop combining accents, the
  joiner inside emoji sequences and the end of a long value, so check the field. On Linux the palette
  does not remember where it stood, and under X11 its shortcuts window cannot record a chord.
- **The system may change what is typed.** On macOS the text substitutions of the system can turn a
  typed value into another one, and the palette and `nkb send` say so when one that is switched on could
  have acted on that very value.
- **Some applications on Windows drop emoji.** On Windows a program that types text sends a character
  beyond the basic plane, such as most emoji, in two halves. Standard Windows fields and Edge put the
  halves back together. Applications built on winit, a windowing library many Rust programs use,
  including ones made with Slint, drop such a character, so a value with emoji arrives without them.
  `nkb send` and the palette cannot see this from outside, so check the field. On macOS and Linux these
  applications get the whole value.
- **Fields decide what happens to control characters.** A value with an escape or a backspace
  character, as in `log-forging`, is typed as text, and many fields on Windows, macOS and X11 drop such
  characters. In WinForms and on macOS a backspace deletes the letter before it, like the Backspace key.
  Terminals and fields under Wayland keep them, and so does the browser extension in a web page, so
  check the field.
- **Choosing a folder uses your system's window.** On Windows and macOS that window runs inside the
  palette, as it does in any program that opens it, so it loads the add-ons other programs give the file
  browser, such as cloud drives and icon overlays, and they may connect to the network while it is open.
  Its path box also copies and pastes by itself when you press the keys for that in it. Dropping the
  folder on the Pack folders window avoids both, except on a palette run as administrator, which Windows
  does not let a program with ordinary rights drop anything on. On macOS a team folder in Documents,
  Desktop or Downloads makes the system ask once whether Naughty Keyboard may read it, and until you
  allow that, the window says the folder could not be read.
- **The pack format is not frozen.** A later release may still change it, and its notes will say how.
  `nkb lint` checks 43 of its 49 rules today, and `nkb lint --explain` lists every one and why a few wait.
- **The programs do not look at the result.** They type the value and do not read what the window
  shows, only the name of its program and the kind of control that has the keyboard. Whether the
  application coped is for you to judge. Marking a result on its own chord is not there yet, so the
  report block is the record. The browser extension does read the one field it typed into, so in a web
  page it can say what the field kept.
- **The extension reaches one page at a time, and not every page.** It works in the page in front, after
  you press one of its shortcuts there, because that is what the browser lets it do without asking for
  every site. A field in a frame from another site is out of its reach, and the panel names that site.
  Browsers keep every extension out of their own pages and their stores. In a password field it types,
  but never reads back what the field kept.
- **It will not type into everything.** `nkb send` refuses a window running with higher privileges than
  itself, because Windows would drop the keystrokes without a word, and a control where keys would act on
  the control and not on text. Where it cannot tell which kind of control has the focus, it sends.
- **A small catalogue.** 384 values in thirty packs is a start. It is chosen to be the values that
  cost the most to miss, and it is not a complete list of anything.

---

## This is not an attack tool

Naughty Keyboard is built for testing software you are responsible for, and the welcome window says
so: use it only on systems you are allowed to test. Most built-in packs hold values that real users and
real data produce. Two packs are different. Injections holds the classic checks for escaping: a quote,
a tag, a template expression and a path. Log forging holds user names that add made-up entries to a
log or hide real ones. The palette marks those packs and each of their values `offensive`, none of
them is an exploit for a known vulnerability, and nothing is typed until you press a shortcut. It
is a way to find out how your own forms behave, not a way to attack someone else's.

---

## Questions

### How is this different from the Big List of Naughty Strings?

That list is a plain file of strings under headings, and a good one. Naughty Keyboard is the rest of the
job. It types the value into the field for you, one press at a time and in a fixed order. It says what
each value usually breaks and what a correct application does. It shows an invisible character as a
marker and counts the value four ways. It turns a finding into a report block for a ticket.

### Does it need the internet?

No. Neither the programs nor the browser extension open a network connection, have an account or send
anything anywhere.

### Is it free?

The program is GPL-3.0-only. The built-in packs are CC-BY-4.0, which each pack states in its `license`
field.

### Where is the pack format written down?

In the rules `nkb lint --explain` lists, and in `tests/packs/`: files a validator must accept and files
it must refuse, each refused one naming the rule it breaks. A separate written specification is not in
this repository yet.

### Can I change the shortcuts?

Yes. Every one of the ten, in the shortcuts window or in `settings.toml`. A chord that would take a key
from every application is refused with the reason.

---

## How it is built

A Rust workspace of seven packages. The layers are enforced by the compiler and not by convention:
reaching upwards is a compile error.

```
nkb-cli ---.
nkb-gui ---+--> nkb-adapters --> nkb-app --> nkb-core
nkb-web ---+         |
nkb-site --'         '--> nkb-sys        (the operating system)
```

`nkb-core` depends on nothing. `nkb-sys` is the only package where `unsafe` compiles. The command line
links no graphical toolkit at all, and the palette uses [Slint](https://slint.dev/) under its GPL-3.0
option. Neither program is a reduced version of the other. `nkb-web` is the same layers compiled to
WebAssembly for the browser extension in `extension/`, which every release builds from the source it
publishes beside it, and `nkb-site` the same for the tools on the website.

---

## Contributing

The thing worth contributing is **values**: the awkward input that cost you an afternoon once, and that
belongs in a pack so nobody else loses it. A pack is a TOML file, and a value without a `breaks` field
is refused, because that field is what the catalogue exists for.

```
nkb new-pack my-pack
nkb lint my-pack.toml
nkb fmt my-pack.toml
```

A pack of your own works at once from your own folder. To share a value with everyone, and while the
format is still moving, **open an issue** with
the [Suggest a value](https://github.com/donislawdev/Naughty-Keyboard/issues/new?template=suggest_value.yml)
form, which asks for the value, what it breaks and where you saw it, rather than a pull request. Bug
reports are welcome the same way. The example files in `tests/packs/` show what a pack may and may not
look like.

Behaviour here follows the [Code of Conduct](CODE_OF_CONDUCT.md), and security problems go through
[SECURITY.md](SECURITY.md) rather than the issue tracker.

---

## Licence

GPL-3.0-only, see [LICENSE](LICENSE). The built-in packs are CC-BY-4.0. The monospace typeface the
palette ships, DejaVu Sans Mono, comes with its own licence in `crates/nkb-gui/ui/fonts/`. The edamame
icon is original artwork drawn for this project and is licensed like the rest of the repository.

Free, no account, no telemetry, and it opens no network connection.

Naughty Keyboard is built with an AI-assisted workflow.

---

<sub>Keywords: naughty strings alternative · test data for forms · edge case test data · input validation
testing · unicode test strings · zero-width space test · trailing space bug · type test data into any
field · QA test data tool · form testing shortcut · CSV formula injection test · impossible date test ·
string length limit test · exploratory testing tool</sub>
