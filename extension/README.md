# The browser extension

Naughty Keyboard for Chrome and Firefox: the same catalogue and the same rules
as the two programs, in the browser, with shortcuts of its own. It is being
built and is not released yet.

## What is here

- `src/` - the extension's scripts and pages: the background, which hears the
  shortcuts, the field adapter (`field.js`), which finds the field, types into
  it and reads back what the field kept, the content script, which loads the
  module and hands the adapter a value, and the side panel.
- `facts/shortcuts.json` - every action of the program with its keys and its
  name, written from the program's own tables by
  `NKB_WRITE_EXTENSION=1 cargo test -p nkb-web --test extension_facts`. Never
  edited by hand: the same test fails when the file and the program disagree.
- `build.py` - builds the module and writes one folder for each browser.
- `tests/` - the tests of `build.py`, the field adapter on a page of every
  kind of field (`fields.py`), and the test that presses a shortcut in both
  browsers (`browser.py`).

The catalogue, the packs' format and everything that decides what a value is
come from `crates/nkb-web`, compiled to WebAssembly - the verdict on what a
field kept of a value too. The scripts here find the field, type into it and
read it back, and keep nothing of the catalogue themselves.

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

`build.py` then checks both folders as they will ship, and stops on a script
that names a way to the network, a page that loads anything from outside the
extension, a manifest that asks for more than it needs, a module that imports
anything but the bridge `wasm-bindgen` writes, and a script that runs in a
page and reaches a member of an object its list does not hold (`PAGE_MEMBERS`):
what the extension reads of a page is that list.

## Shortcuts

The extension answers to the letters of the program's shortcuts: `Alt+Shift`
and the letter on Windows and Linux, `Control+Shift` and the letter on macOS.

Chrome lets an extension suggest four shortcuts, and on Windows and Linux it
does not assign `Alt+Shift+N`, `P`, `R` and `B`, which are its own shortcuts
there. Set them once on the page `chrome://extensions/shortcuts`. In Firefox,
`Alt+Shift+B`, `H` and `S` open its menus, so those three are not suggested on
Windows and Linux. Set them on the page `about:addons`, under Manage Extension
Shortcuts in the menu of the gear.

## Test

```
python -m unittest discover -s extension/tests -p "test_*.py"
python extension/tests/fields.py
python extension/tests/browser.py
```

The first needs nothing but Python. The other two need
`pip install -r extension/tests/requirements.txt` and download the browsers
themselves. `fields.py` runs the field adapter in both browsers without a
screen, on fields of every kind and on pages whose code changes what goes in.
`browser.py` needs Linux with Xvfb, openbox and xdotool: it opens both browsers
on a screen with no monitor and presses the shortcut there. The `extension` job
of CI runs all three.
