# The browser extension

Naughty Keyboard for Chrome and Firefox: the same catalogue and the same rules
as the two programs, in the browser, with shortcuts of its own. Every release
carries it, built from the source it publishes beside it, and what it reads
and keeps is in the main [README](../README.md#the-browser-extension).

## What is here

- `src/` - the extension's scripts and pages: the background, which hears the
  shortcuts and the panel's clicks, runs each press and is the one place that
  writes what the extension keeps, the field adapter (`field.js`), which finds
  the field, types into it - in place of all it holds, or at the cursor - and
  reads back what it holds and what the page says of it (`aria-invalid` and
  the text its `aria-errormessage` and `aria-describedby` point at), the
  content script, which runs a press that types in the page, keeps the field
  the value went into and reads what the page says of it again when the
  background asks - half a second after the press and when the report block is
  copied - and, at the press of "Find a value", reads the rule the field
  declares (`maxlength` and `minlength`, or the `min`, `max` and `step` of a
  number field and the `min` and `max` of a date field), the form adapter
  (`form.js`), which runs only when the tester asks to check the form: it
  finds the fields of that form, types into each and leaves it, keeps the page
  from submitting the form meanwhile, and puts back what the fields held, the
  side panel: its view (`panel-view.js`, with the bands and
  the windows of the panel in `view/`), which draws a model of finished text and
  holds no logic, its controller (`panel.js`),
  which also reads the pack files of a folder the tester imports, and its
  style sheet, and in Chrome a page with no window (`offscreen.html`), which
  puts the report block on the clipboard.
- `gallery/` - every state of the side panel, drawn by the panel's own view
  and style sheets from the models the module makes after real presses
  (`states.js`, written by
  `NKB_WRITE_EXTENSION=1 cargo test -p nkb-web --lib gallery`, never edited by
  hand: the same test fails when the file and the module disagree). Not part
  of the extension.
- `facts/shortcuts.json` - every action of the program with its keys and its
  name, written from the program's own tables by
  `NKB_WRITE_EXTENSION=1 cargo test -p nkb-web --test extension_facts`. Never
  edited by hand: the same test fails when the file and the program disagree.
- `build.py` - builds the module and writes one folder for each browser.
  `python extension/build.py --site-facts` writes only what the website says
  about the extension, `web/data/facts/extension.json`: the oldest browsers,
  the permissions and the chords each browser is asked for. `tests/` fails
  when that file and the build disagree.
- `firefox_menus.py` - writes the letters that open Firefox's menus in each of
  its languages, `crates/nkb-web/src/firefox_keys/menus.rs`, from the texts
  Mozilla publishes. Run it again when Firefox gains or renames a menu.
- `tests/` - the tests of `build.py` and `firefox_menus.py`, the field adapter on a page of every
  kind of field (`fields.py`), the form adapter on a page of every kind of form
  (`forms.py`), the gallery drawn in both browsers
  (`panel_render.py`), and the test that presses a shortcut in both browsers
  (`browser.py`) and there checks a whole form from the real side panel
  (`whole_form.py`).

The panel looks like the program's palette because it draws with the same
design tokens: `build.py` writes `tokens.css` from
`crates/nkb-gui/ui/tokens.slint`, and the panel carries the program's
typeface for values, DejaVu Sans Mono, with its licence. The extension's icons
are the program's icon too: `build.py` takes them out of
`crates/nkb-gui/assets/edamame.icns`, which holds the drawing at every size
from 16 px up.

The catalogue, the packs' format, the walk through a pack and everything that
decides what a value is come from `crates/nkb-web`, compiled to WebAssembly -
the program's own sequence, the verdict on what a field kept of a value and
the panel's model too. The module runs in three places: the background, the
page a shortcut typed into, and the panel. What the extension keeps are four
texts the module writes and reads, which the scripts only store: the settings,
the session, the last check of a form, and the copy of an imported pack folder -
the pack files that lie in the folder itself, each checked by the rules of
`nkb lint`. The scripts
here find the field, type into it and read it back, and keep nothing of the
catalogue themselves.

## Build

Needs the Rust toolchain with the `wasm32-unknown-unknown` target, and the
`wasm-bindgen` tool at the version `Cargo.lock` holds for the `wasm-bindgen`
crate (`build.py` says which and refuses another).

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version <the version in Cargo.lock> --locked
python extension/build.py
```

It writes `target/extension/chrome/` and `target/extension/firefox/`. Load one
as an unpacked extension: in Chrome on the page `chrome://extensions` with the
developer mode on, in Firefox on the page `about:debugging`, under This Firefox.

The same sources give the same bytes on any Linux on x86-64 with the same Rust
and `wasm-bindgen`, whatever the folder and the user: `build.py` tells the
compiler to write the folder Cargo downloads crates into as `<cargo>`, and its
check refuses a module that names a home folder or the folder it was built in.
A build on another processor, or on Windows or macOS, gives a module that works
the same and differs in its bytes, because Cargo names each crate with the
system the compiler runs on, and Windows writes its paths with backslashes.

A release builds the extension on Ubuntu 24.04 on ARM64, the machine the review
at addons.mozilla.org builds on, and from the source it publishes beside the two
archives, `nkb-extension_<version>_source.tar.gz`. It builds them twice, in two
folders, and stops when they differ. `EXTENSION-BUILD.md` in that source names
the Rust, the `wasm-bindgen` and the one command that build them again
(`python3 .github/scripts/release.py extension`).

`build.py` then checks both folders as they will ship, and stops on a script
that names a way to the network, a page that loads anything from outside the
extension, a manifest that asks for more than it needs, a module that imports
anything but the bridge `wasm-bindgen` writes, and a script that runs in a
page and reaches a member of an object its list does not hold (`PAGE_MEMBERS`):
what the extension reads of a page is that list. It also stops on a style
sheet that writes a colour or a length instead of naming a token, names a
token there is not, or loads a file from outside the extension, and on a
script or a page that sets a style on an element. And it stops on words a
person would read that a script or a page holds itself: every such word comes
through a translation key, a sentence of the module's words in Rust or a
message in `_locales`, so that a second language is a translation and not a
search through the scripts (`NOT_FOR_PEOPLE` lists the few words that only
the code compares, or only the browser's console shows).

## Shortcuts

The extension answers to the letters of the program's shortcuts: `Alt+Shift`
and the letter on Windows and Linux. On macOS Chrome takes `Control+Shift` and
the letter, and Firefox the program's own chords, `Command+Option` and the
letter - in Firefox on a Mac a text field keeps several `Control+Shift` chords
for moving its cursor, so the extension would not hear them there.

A few differ:

- "Find a value" is `Alt+Shift+L` on Windows, because neither browser gets
  `Alt+Shift+Space` there - Firefox opens the window's menu with it. In
  Firefox on macOS it is `Command+Option+L`, because Firefox keeps
  `Command+Option+F` for itself.
- "Previous pack" has no shortcut in Firefox on macOS, because Firefox keeps
  `Command+Option+Z` for itself. Choose one as described below.

While the Naughty Keyboard program runs, its shortcuts come first where the
chord is the same: on Windows, and in Firefox on macOS.

Chrome lets an extension suggest four shortcuts, and on Windows and Linux it
does not assign `Alt+Shift+N`, `P`, `R` and `B`, which are its own shortcuts
there. Set them once on the page `chrome://extensions/shortcuts`.

In Firefox on Windows and Linux, `Alt+Shift` and the letter of a menu opens
that menu, and the extension never hears the press. The letters depend on the
language of Firefox, so the extension does three things, all decided in
`crates/nkb-web/src/firefox_keys.rs`:

- The manifest asks for no letter that opens a menu in English. "Go back one
  value and type it" is `Alt+Shift+Comma`, "Skip a value" is `Alt+Shift+7` and
  "Copy a report of the last value" is `Alt+Shift+9`. "Show or hide the panel"
  has none, because `H` opens the Help menu.
- When it is installed or updated, the extension looks at the language and
  gives a shortcut whose letter opens a menu another key, `Alt+Shift+Period`
  for `N` and so on. It changes only a shortcut that is still the manifest's
  own.
- The panel names every shortcut that opens a menu all the same, after a
  change of the language for example.

Only the letters A to Z are looked at. In a language whose menus have letters
of another script, such as Russian, the extension keeps the shortcuts of the
manifest and the panel says nothing about menus.

To set a shortcut yourself in Firefox, open `about:addons` and choose Manage
Extension Shortcuts in the menu of the gear.

## Test

```
python -m unittest discover -s extension/tests -p "test_*.py"
python extension/tests/fields.py
python extension/tests/forms.py
python extension/tests/panel_render.py
python extension/tests/browser.py
```

The first needs nothing but Python. The others need
`pip install -r extension/tests/requirements.txt` and download the browsers
themselves. `fields.py` runs the field adapter in both browsers without a
screen, on fields of every kind and on pages whose code changes what goes in.
`forms.py` checks whole forms the same way: which fields get a value and which
are left alone, what the page hears, that the form is not submitted, and that
what the fields held is back.
`panel_render.py` draws every state of the gallery in both browsers without a
screen, saves a picture of each in `target/tmp/extension-render/`, and fails
on a state wider than the panel, a cut text with no tooltip, or the next value
and the status line scrolled out of a short panel. `browser.py` needs Linux
with Xvfb, openbox, xdotool and xclip: it opens both browsers on a screen with
no monitor and presses the shortcuts there - one value of the pack after
another, then on a second page the walk back and forward through the pack and
the copy of the report block, which it reads from the system's clipboard, and
what a page that checks a field on leaving it says in the block copied after
the focus left - and in Chrome reads the panel the presses left, and what a
page that checks after a pause in the typing said half a second after the
press, in the panel and in the block its Copy puts on the clipboard, opens and
closes the panel with its
shortcut, and types a query into the panel's "Find a value", whose choice is
the value the next press types. On a field that declares `maxlength` and on one
that declares `min` and `max`, "Find a value" offers that rule, and the values
of the generator window it opens are what the next presses type. Then, in Chrome, it imports a folder of packs through
the panel's pack folder window - the test answers the browser's folder picker
itself, as the picker does not open on a screen with no monitor - checks what
the window says of a pack that does not load, types a value of an imported
pack in a fresh page and forgets the folder again. In the panel's Tools window
it pastes with a real press of Ctrl+V, reads the list of characters against
what was on the clipboard, compares two texts that fill both boxes, and pastes
into a box that is full. The `extension` job of CI runs all four.
