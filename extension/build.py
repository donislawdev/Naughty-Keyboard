"""Builds the browser extension for Chrome and for Firefox, and checks what it built.

    python extension/build.py [--out DIR] [--module DIR]

Writes `target/extension/chrome/` and `target/extension/firefox/`, each a folder a
browser loads as an unpacked extension. The steps:

1. The module: `crates/nkb-web` built for `wasm32-unknown-unknown` with the
   `extension` profile of the workspace manifest.
2. The bridge: `wasm-bindgen --target no-modules`, which writes `nkb_web.js` and
   `nkb_web_bg.wasm`. A script that is not an ES module, because the same file
   has to run as a content script and in Chrome's service worker, and neither
   takes `import`. The tool must be the exact version Cargo.lock holds for the
   `wasm-bindgen` crate, or the two halves of the bridge do not match, so this
   reads the lock and refuses any other.
3. The files of `extension/src/`, a manifest for each browser and the messages
   with the name of every shortcut.
4. The check, on the folder as it will ship - see `verify`. It reads what was
   built, the bridge wasm-bindgen wrote included, because that is what runs.

`--module DIR` takes the bridge from a folder where an earlier run left it and
skips steps 1 and 2, for a machine with no Rust toolchain.

Why the two manifests differ, and what was measured for each rule: the
comments below.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "extension" / "src"
FACTS = ROOT / "extension" / "facts" / "shortcuts.json"
# The program's design dictionary, the one place a colour, a length or a size is
# written down. The panel takes it as CSS variables, so the two toolkits draw
# with one palette.
TOKENS = ROOT / "crates" / "nkb-gui" / "ui" / "tokens.slint"
HEART = ROOT / "crates" / "nkb-gui" / "ui" / "components" / "heart.slint"
TOKENS_CSS = "tokens.css"
# The typeface values are shown in, as the program carries it, and its licence,
# which every copy of it carries too.
FONTS = ROOT / "crates" / "nkb-gui" / "ui" / "fonts"
FONT_FILE = "DejaVuSansMono.ttf"
FONT_LICENCE = "LICENSE-DejaVu.txt"

# The extension's icons are the PNG entries of the programs' macOS icon, at the
# sizes a browser asks for: one drawing for the programs and the extension, and
# no image of the extension's own to fall behind it. The Chrome Web Store
# requires the 128 px one in the package.
ICON_SOURCE = ROOT / "crates" / "nkb-gui" / "assets" / "edamame.icns"
ICON_SIZES = (16, 32, 64, 128)
TOOLBAR_SIZES = (16, 32)
ICON_FOLDER = "icons"
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"

BROWSERS = ("chrome", "firefox")

# What wasm-bindgen writes, and what the scripts load by these names.
BRIDGE = "nkb_web.js"
MODULE = "nkb_web_bg.wasm"

# Firefox keeps an extension by this identifier for good once it is published
# on addons.mozilla.org, so it never changes.
GECKO_ID = "naughty-keyboard@donislawdev.com"

# The oldest browsers the manifest admits: the oldest releases the whole of
# tests/browser.py passed on, measured 2026-12-14. Chrome 150 also covers Edge,
# which reads the same key. Firefox 153 is the oldest ESR Mozilla supports on
# the systems the programs run on. Older releases have what the extension uses
# (`sidePanel.open` from Chrome 116, the consent for data collection from
# Firefox 140) and are not claimed, because nothing measured them end to end.
MINIMUM_CHROME = "150"
MINIMUM_FIREFOX = "153.0"

# The extension's own pages - the background and the panel - may load scripts,
# styles and images only from the extension, compile the module, and reach
# nothing over the network: `connect-src 'self'` lets a page read the
# extension's own files and nothing else. A content script is not under this
# policy, which is why `verify` reads the scripts as well.
CONTENT_SECURITY_POLICY = "; ".join((
    "default-src 'none'",
    "script-src 'self' 'wasm-unsafe-eval'",
    "connect-src 'self'",
    "style-src 'self'",
    "img-src 'self'",
    "font-src 'self'",
    "object-src 'none'",
    "base-uri 'none'",
    "form-action 'none'",
))

# What each browser is asked for, and nothing else. `activeTab` is the page the
# tester pressed a shortcut on, `scripting` puts the content script there,
# `storage` keeps the extension's own state. `sidePanel` is Chrome's panel,
# which Firefox has as a manifest key instead.
#
# The report block goes to the clipboard from a page of the extension's own,
# because a page that is not a secure context gives a script no clipboard. In
# Chrome that page is a document with no window (`offscreen`), which writes the
# clipboard only with `clipboardWrite`: Chrome says at install that the
# extension may change what is copied. Firefox's background writes it with no
# permission. Measured on Linux on 2026-12-03.
PERMISSIONS = {
    "chrome": ["activeTab", "scripting", "storage", "sidePanel", "offscreen", "clipboardWrite"],
    "firefox": ["activeTab", "scripting", "storage"],
}

# Pages only one browser needs, and the browser that gets them.
ONLY_IN = {"offscreen.html": "chrome", "offscreen.js": "chrome"}

# Chrome takes four suggested shortcuts at most, and a manifest with a fifth
# does not load at all ("Too many shortcuts specified"). These four are the
# actions a tester presses most. On Windows and Linux Chrome may leave them
# unassigned, because `Alt+Shift+N`, `P`, `R` and `B` are Chrome's own
# shortcuts there - the tester sets what is left once on the browser's shortcut
# page. Chrome for Testing 158 and 159 assigned none of the four on 2026-12-02,
# and on 2026-12-14 Chrome 158 on Windows and Edge 159 on Linux assigned only
# `N`. On macOS Chrome assigns all four.
CHROME_SUGGESTED = ("next-value", "previous-value", "repeat-last", "copy-report")
CHROME_LIMIT = 4
# The systems Chrome assigns all of those suggestions on, as measured above.
CHROME_ASSIGNS_ON = ("mac",)

# Firefox assigns every suggestion, but on Windows and Linux a letter that opens
# one of its menus never reaches the extension, and the letters depend on the
# browser's language. Which keys it is asked for there, and which the extension
# takes instead once it is installed, are decided in one place,
# crates/nkb-web/src/firefox_keys.rs, and reach this file with the facts:
# `firefox` on Linux, `firefox_windows`, and `firefox_instead`.

# The modifiers of the families (`D209` point 7): the program's letters with
# `Alt+Shift` on Windows and Linux, and in Chrome on macOS with
# `Control+Shift`, because Chrome refuses `Ctrl+Alt` and `Command+Option` in
# any form and `Option+Shift` types characters on a Mac.
FAMILY = "Alt+Shift+"
# The fact that holds Firefox's key on each of its two systems with menus on
# letters, and the keys a menu can take.
FIREFOX_KEY = {"windows": "firefox_windows", "linux": "firefox"}
LETTERS = tuple("ABCDEFGHIJKLMNOPQRSTUVWXYZ")
CHROME_MAC_FAMILY = "MacCtrl+Shift+"

# Firefox on macOS takes the program's own chords there, `Command+Option` and
# the letter (`D209` point 13, the owner's choice). With the keyboard in a
# page's text field Firefox lets the field have a chord before the extension,
# and the field moves and selects with `Control+Shift+N`, `P`, `A`, `F` and `B`
# - macOS's editing keys - so those commands never fired there (Chrome takes a
# command before the page). `Option+Shift` types a character, and
# `Control+Option+F` and `B` move by a word. Of the program's chords Firefox
# keeps `Command+Option+F` and `Z` for itself, outside a field too: "Find a
# value" has `L` there, as on Windows, and "Previous pack" is left for the
# tester to choose. Measured with Firefox 161 on macOS 27.2.1 on 2026-12-08.
FIREFOX_MAC_FAMILY = "Command+Alt+"
FIREFOX_MAC_KEYS = {"open-packs": "L", "previous-pack": None}
# A chord Chrome does not load the manifest for: `Ctrl+Alt` under any platform
# key, and `Command` or `MacCtrl` with `Alt` under `mac`.
CONTROL_WITH_ALT = re.compile(r"\b(Ctrl|Command|MacCtrl)\+Alt\b|\bAlt\+(Ctrl|Command|MacCtrl)\b")

# What a script of the extension may never name: every way a page or a worker
# sends something over the network. A word, not a call, so a name kept in a
# variable is found too.
NO_NETWORK = re.compile(
    r"\b(XMLHttpRequest|WebSocket|WebTransport|EventSource|sendBeacon|RTCPeerConnection"
    r"|Worker|SharedWorker|navigator\.connection)\b|https?://|wss?://"
)
# `fetch(` is the one way in that the extension needs: each of the three places
# the module runs reads it from the extension itself. Allowed only where
# registered, only as many times as registered, with the reason, and in the
# extension's own scripts only on the module's file.
FETCHES = {
    # The module's file, by `runtime.getURL`: the press that types, in a page.
    "content.js": 1,
    # The same: every other press, and what the extension keeps.
    "background.js": 1,
    # The same: the panel's model and the texts its Copy buttons copy.
    "panel.js": 1,
    # wasm-bindgen's loader, for a caller that hands it an address. Every
    # caller hands it the bytes, so this path never runs.
    BRIDGE: 1,
}
MODULE_FETCH = re.compile(r"\bfetch\(ext\.runtime\.getURL\(MODULE_FILE\)\)")
# `tabs.create(` opens a page in a tab of the browser. Allowed only where
# registered and only as many times as registered: in the panel, on the
# tester's click, for the browser's own page of shortcuts and for a page of the
# project at the panel's foot - whose address the module gives (`page_of`,
# `about.rs` in crates/nkb-web), since NO_NETWORK keeps every address out of a
# script. The browser makes the connection, as for the palette's links.
TABS_OPENED = {"panel.js": 2}
TAB_CALL = re.compile(r"\btabs\.create\s*\(")
MODULE_FILE_NAME = re.compile(r'\bconst MODULE_FILE = "([^"]+)";')
# `importScripts(` loads a script into a worker from wherever it names: Chrome's
# background loads the module's bridge with it, which Firefox lists in the
# manifest instead. Allowed only where registered, and only on the bridge. The
# word itself stands only there and in a test of whether the worker has it.
IMPORTS = {"background.js": ['"%s"' % BRIDGE]}
IMPORT_CALL = re.compile(r"\bimportScripts\s*\(\s*([^)]*?)\s*\)")
IMPORT_WORD = re.compile(r"\bimportScripts\b")
IMPORT_TEST = re.compile(r"\btypeof\s+importScripts\b")
# The ways a script reads the clipboard by itself, which none of the extension's
# has, and how many times each reads what the browser hands over with a paste
# of the tester's own: the panel once, for a box of its Tools window.
CLIPBOARD_READ = re.compile(r"""\breadText\b|\bclipboard\s*(?:\?\.|\.)\s*read\b|\bexecCommand\(\s*["'`]paste""")
PASTES = {"panel.js": 1}
PASTE_DATA = re.compile(r"\bclipboardData\b")
# `import ... from "./view/parts.js";` loads a part of the panel's view. Only
# written so, at the start of a line, and only from a file of the extension. An
# `import(` or an `export ... from` would load a script this does not see. A
# member or a key of that name, as in the panel's message, loads nothing.
STATIC_IMPORT = re.compile(r"""^import\b[^;"']*?\bfrom "([^"]+)";$""", re.M)
MODULE_WORDS = re.compile(r"""(?<![.$\w])import\b(?!\s*:)|\bexport\b[^;{}]*\{[^}]*\}\s*from\b|\bexport\s*\*""")
DYNAMIC_IMPORT = re.compile(r"\bimport\s*\(")

# An import of the module is the bridge that wasm-bindgen writes, or nothing.
MODULE_IMPORTS = re.compile(r"__wbindgen_\w+|__wbg_\w+")

# The scripts the extension writes that run in a page, beside the bridge.
PAGE_SCRIPTS = ("field.js", "form.js", "content.js")

# Every member the page scripts reach, `.name` - a property they read or set,
# a method they call - and nothing else (`D209` and `D221`: the extension reads
# the field the tester is typing into, and the fields of its form only when the
# tester asks for a check of the form). Every name here is used, so the list is
# what the scripts do: a new name is an edit to this list with its reason, and
# a name a script stops using goes from it.
#
# What this cannot see is which object a name is read from. `value` is here
# for the field, and nothing in a list of names keeps a script from reading the
# value of another element: the tests on pages (tests/fields.py) and a review
# of every edit to this list do.
PAGE_MEMBERS = frozenset({
    # The field with the focus and the way to it: down the active elements of
    # the page, its frames of the same origin and shadow roots, up to the
    # editor that holds a rich text field. A frame of another origin is named
    # by its origin alone.
    "activeElement", "contentDocument", "shadowRoot", "openOrClosedShadowRoot", "dom",
    "getRootNode", "parentElement", "isContentEditable", "localName", "type",
    "matches", "readOnly", "src", "origin", "ownerDocument", "defaultView", "Event",
    # Typing in place of what the field holds - its whole content selected -
    # or where its cursor is: one edit, and whether the field heard it.
    "select", "getSelection", "selectAllChildren", "execCommand", "addEventListener",
    "removeEventListener", "dispatchEvent",
    # What the field holds before an edit at the cursor and after the edit -
    # never asked of a password field - what the page declares about it and
    # what the browser's checks say.
    "value", "innerText", "maxLength", "minLength", "pattern", "min", "max", "step", "required",
    "inputMode", "autocomplete", "validity", "valueMissing", "typeMismatch", "patternMismatch",
    "tooLong", "tooShort", "rangeUnderflow", "rangeOverflow", "stepMismatch", "badInput",
    "customError", "validationMessage",
    # What names the field, read before a value goes in, for the report block
    # and the panel: its id and name, its label - the elements its
    # aria-labelledby points at, its aria-label, its label elements, its
    # placeholder, without the text of any field inside them - and the style
    # that changes its letters.
    "getAttribute", "id", "labels", "placeholder", "getElementById", "childNodes", "nodeType",
    "nodeValue", "item", "getComputedStyle", "textTransform",
    # What the page says of the field a value went into, as it goes in and
    # again later: its aria-invalid and the text of the elements its
    # aria-errormessage and aria-describedby point at, read as a label is. The
    # field is kept weakly with the session its press left and the time it went
    # in, and typing into it since that the browser marks as the person's own
    # ends what the page's answer is about.
    "answerOf", "put_into", "page_answered", "deref", "isConnected", "isTrusted", "now", "round",
    # The extension and its module: the press, over the field the adapter
    # hands it, and the press of "Find a value", which asks the module only
    # for the rule the field declares.
    "browser", "chrome", "runtime", "getURL", "arrayBuffer", "then", "press", "pageField",
    "nkbField", "nkbFieldAdapter", "find_opened_on",
    # The scripts' own objects: a field found, a refusal, an error's words, the
    # field the last value went into.
    "element", "kind", "how", "password", "refused", "message", "field", "left", "at", "typed",
    "heard",
    # The check of a form (form.js), only when the tester asks for it: the
    # elements of the page in its order, the form each field belongs to, out of
    # a shadow root or a frame too, and whether a person can see the field.
    "createTreeWalker", "nextNode", "form", "closest", "host", "frameElement", "checkVisibility",
    "getBoundingClientRect", "right", "bottom", "width", "height", "scrollX", "scrollY",
    # Into each field and out of it again, as a person fills a form in, with
    # the events a page without the focus did not get, and the page kept from
    # sending the form meanwhile.
    "focus", "blur", "FocusEvent", "preventDefault", "stopImmediatePropagation",
    # The field adapter's own functions, which the form adapter builds on, and
    # what the two and the script that drives them hand to each other: the
    # fields found, how many are left and why, how often the form was stopped,
    # and what was put back.
    "nkbFormAdapter", "fieldObject", "innermost", "described", "put", "textOf", "isOne",
    "frameDocument", "editingHost", "formCheck", "putBack", "fields", "scope", "focused",
    "release", "stopped", "text", "back", "changed", "gone", "end", "check", "found", "filled",
    # The module's check of a form (crates/nkb-web/src/form/filling.rs).
    "FormCheck", "count", "fill", "read_again", "free",
    # JavaScript itself.
    "add", "charCodeAt", "clear", "filter", "flat", "forEach", "freeze", "from", "get", "has",
    "includes", "join", "keys", "length", "map", "pop", "push", "replace", "reverse", "set",
    "slice", "split", "trim",
})

# Ways to reach a member the list cannot see, and names that reach the page or
# the person without a member: refused in a page script outright.
COMPUTED_MEMBER = re.compile(r"(?:\?\.|(?<![\w$])(?!(?:const|let|var|return|of|in|typeof)\b)"
                             r"[\w$]+|[)\]])\s*\[")
TAKEN_APART = re.compile(r"\b(?:const|let|var)\s*\{")
UNSEEN_REACH = re.compile(r"(?<![.\w$])(eval|Function|Reflect|Proxy|setTimeout|setInterval"
                          r"|location|localStorage|sessionStorage|indexedDB|cookieStore|history"
                          r"|opener|parent|top|frames)(?![\w$])")
# The browser's description of the person and their machine, its clipboard and
# its ways out: never named in a page script. The report block goes to the
# clipboard from a page of the extension's own (PERMISSIONS).
NAVIGATOR = re.compile(r"(?<![.\w$])navigator(?![\w$])")
MEMBER = re.compile(r"(?<!\.)(?:\?\.|\.)(?!\.)\s*([A-Za-z_$][\w$]*)")

# One design token of the program, as `tokens.slint` writes it, and the form of
# its value for each kind. A value in another form - an expression, a unit CSS
# reads otherwise - stops the build rather than reaching a style sheet wrong.
TOKEN = re.compile(r"^\s*out property <(\w+)> ([a-z][a-z0-9-]*): (.+?);")
TOKEN_VALUE = {
    "color": re.compile(r"#[0-9A-Fa-f]{6}"),
    "length": re.compile(r"\d+(\.\d+)?px"),
    "int": re.compile(r"\d+"),
    "float": re.compile(r"\d+\.\d+"),
    "string": re.compile(r'"[^"\\]*"'),
}
# A colour or a length written into a style sheet of the extension instead of
# named from the dictionary (the owner's GUI rules 1 and 12): a colour in any
# notation, or a number with a unit. A bare number is allowed - a weight of a
# flexible box, an order - since it is no colour and no length.
RAW_STYLE = re.compile(
    r"#[0-9A-Fa-f]{3,8}(?![\w-])"
    r"|(?<![\w-])(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\("
    r"|(?<![\w.-])\d*\.?\d+(?:px|em|rem|pt|pc|cm|mm|in|ex|ch|vw|vh|vmin|vmax|%)(?![\w-])"
)
TOKEN_USE = re.compile(r"var\(\s*--([\w-]+)")
STYLE_URL = re.compile(r"""url\(\s*["']?([^"')\s]+)""")
# A style written by hand on an element, which no style sheet guard reads: in
# a script with its strings emptied, and the attribute named in a string.
INLINE_STYLE = re.compile(r"\.style\b|\bstyle\s*=|\bcssText\b|\bsetProperty\b")
STYLE_ATTRIBUTE = re.compile(r"""setAttribute(?:NS)?\(\s*(?:[^,]*,\s*)?["'`]style["'`]""")

# The words a script of the extension may hold itself, each with why no person
# reads it as the extension's own: a name the browser gives and the code
# compares with what it hands over, or a line for the browser's console. Every
# other word a person sees comes through a translation key (`D209` pkt 17).
NOT_FOR_PEOPLE = {
    "use strict": "the directive of a strict script",
    "Escape": "the name the browser gives the key, compared with KeyboardEvent.key",
    "Tab": "the name the browser gives the key, compared with KeyboardEvent.key",
    "Space": "the name the browser gives the key, compared with KeyboardEvent.code",
    "Chromium": "the brand every browser built on Chromium lists beside its own",
    "Naughty Keyboard:": "the start of a line in the browser's console, for a developer",
    "this browser has no side panel to open": "a reason only the browser's console shows",
}
# The product's name, which a page of the extension carries in its title in
# every language, as the browser's list of extensions does.
PRODUCT = "Naughty Keyboard"
CSS_CLASS = re.compile(r"\.([A-Za-z][\w-]*)")
# Where Cargo keeps the source of a crate it downloaded, in a path a crate's
# panic message names.
CRATE_SOURCE = re.compile(rb"registry[\\/]src[\\/]")
# A class or a selector that only hooks an element - `generator-list`, `.pick`,
# `button` - rather than a word: a dot in front, a hyphen inside, or the name
# of an element the panel draws.
CLASS_LIKE = re.compile(r"\.?[a-z][a-z0-9]*(?:-[a-z0-9]+)+|\.[a-z][a-z0-9]*|button|input|div|span")
TEMPLATE_PART = re.compile(r"\$\{[^}]*\}")
CAPITAL_WORD = re.compile(r"[A-Z][a-z]")


class BuildError(Exception):
    """The build cannot go on, with the sentence that says why."""


# ---- the module -----------------------------------------------------------------------

def locked_version(crate):
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    versions = {p["version"] for p in lock.get("package", []) if p["name"] == crate}
    if len(versions) != 1:
        raise BuildError("Cargo.lock holds %d versions of %s, not one" % (len(versions), crate))
    return versions.pop()


def run(command):
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    if done.returncode != 0:
        raise BuildError("%s failed:\n%s%s" % (" ".join(command), done.stdout, done.stderr))
    return done.stdout


# Where the folder Cargo downloads crates into stands in the module. A crate
# names its own source file in a message it may panic with, and that path
# starts in the home folder of whoever built the module: it would be in the
# file the stores ship, and it would differ on the machine of the review at
# addons.mozilla.org, which builds the extension again and finds no difference
# or refuses it. Our own crates are named from the workspace root, and the
# standard library is named `/rustc/<commit>` by the toolchain itself. A name
# no real folder has, so that a path left as it was - `/usr/local/cargo` in the
# official Rust image - cannot pass for one put here.
CARGO_HOME_IN_MODULE = "<cargo>"


def cargo_home():
    return Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo")


def module_flags():
    """The compiler's flags for the module: these and no others.

    Set whole rather than added to what the environment holds, because a flag
    of the builder's own - a processor's features, a level of debug
    information - would make a module that differs from the one shipped.
    """
    homes = {str(cargo_home()), str(cargo_home().resolve())}
    return ["--remap-path-prefix=%s=%s" % (home, CARGO_HOME_IN_MODULE) for home in sorted(homes)]


def module_environment():
    env = {k: v for k, v in os.environ.items() if k not in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS")}
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(module_flags())
    return env


def build_module(work, package="nkb-web", bridge="no-modules"):
    """Builds the module of `package` and its bridge into `work`, and returns `work`.

    `bridge` is what `wasm-bindgen` calls its target. The website's tools have a module
    of their own, built from here by `web/build_tools.py`.
    """
    wanted = locked_version("wasm-bindgen")
    try:
        said = run(["wasm-bindgen", "--version"]).split()
    except FileNotFoundError:
        raise BuildError(
            "wasm-bindgen is not installed. Install the version Cargo.lock holds:\n"
            "  cargo install wasm-bindgen-cli --version %s --locked" % wanted) from None
    if said[-1:] != [wanted]:
        raise BuildError(
            "wasm-bindgen %s is installed and Cargo.lock holds %s. Install that one:\n"
            "  cargo install wasm-bindgen-cli --version %s --locked" % (said[-1], wanted, wanted))
    # Code of ours that only this target compiles is linted by nothing else, so
    # a warning of the compiler here stops the build.
    done = subprocess.run(["cargo", "build", "-p", package, "--target", "wasm32-unknown-unknown",
                           "--profile", "extension", "--locked"],
                          cwd=ROOT, capture_output=True, text=True, env=module_environment())
    warnings = [line for line in done.stderr.splitlines() if line.startswith("warning")]
    if done.returncode != 0 or warnings:
        raise BuildError("the module did not build cleanly:\n" + done.stderr)
    built = ROOT / "target" / "wasm32-unknown-unknown" / "extension" / (
        package.replace("-", "_") + ".wasm")
    if work.exists():
        shutil.rmtree(work)
    run(["wasm-bindgen", "--target", bridge, "--no-typescript", "--out-dir", str(work),
         str(built)])
    return work


# ---- the manifests --------------------------------------------------------------------

def program_version():
    """The version of the programs, which the extension shares (`D209`).

    A browser reads a version as up to four numbers. A release candidate such as
    `0.5.0-rc.1` is `0.5.0` to the browser, and Chrome also shows the whole name.
    """
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    full = cargo["workspace"]["package"]["version"]
    numbers = re.match(r"\d+(\.\d+){0,3}", full)
    if not numbers:
        raise BuildError("the workspace version %r does not start with a number" % full)
    return numbers.group(0), full


def message_name(action_id):
    return "command_" + action_id.replace("-", "_")


def commands(browser, actions):
    out = {}
    for action in actions:
        command = {"description": "__MSG_%s__" % message_name(action["id"])}
        keys = {}
        if browser == "chrome":
            if action["id"] in CHROME_SUGGESTED:
                keys = {"default": FAMILY + action["key"],
                        "mac": CHROME_MAC_FAMILY + action["mac_key"]}
        else:
            if action["firefox"]:
                keys["default"] = FAMILY + action["firefox"]
            mac = FIREFOX_MAC_KEYS.get(action["id"], action["mac_key"])
            if mac:
                keys["mac"] = FIREFOX_MAC_FAMILY + mac
            elif "default" in keys:
                # A default would reach macOS too, as `Option+Shift`.
                keys = {"windows": keys["default"], "linux": keys["default"]}
            if action["firefox_windows"] != action["firefox"]:
                keys["windows"] = FAMILY + action["firefox_windows"]
        if keys:
            command["suggested_key"] = keys
        out[action["id"]] = command
    return out


def manifest(browser, actions):
    version, full = program_version()
    out = {
        "manifest_version": 3,
        "name": "__MSG_extName__",
        "description": "__MSG_extDescription__",
        "default_locale": "en",
        "version": version,
        "permissions": PERMISSIONS[browser],
        "content_security_policy": {"extension_pages": CONTENT_SECURITY_POLICY},
        "icons": icon_set(ICON_SIZES),
        "action": {"default_title": "__MSG_actionTitle__", "default_icon": icon_set(TOOLBAR_SIZES)},
        "commands": commands(browser, actions),
    }
    # The module is read by the content script from inside the page's tab, so
    # the page's origin has to be let in. Chrome then hands it out under an
    # identifier made new for each session, so a page cannot use the file to
    # tell that the extension is installed. Firefox gives every installation a
    # random identifier of its own anyway.
    resource = {"resources": [MODULE], "matches": ["<all_urls>"]}
    if browser == "chrome":
        out["version_name"] = full
        out["minimum_chrome_version"] = MINIMUM_CHROME
        out["background"] = {"service_worker": "background.js"}
        out["side_panel"] = {"default_path": "panel.html"}
        resource["use_dynamic_url"] = True
    else:
        # The module's bridge first: Chrome's worker loads it itself.
        out["background"] = {"scripts": [BRIDGE, "background.js"]}
        out["sidebar_action"] = {
            "default_panel": "panel.html",
            "default_title": "__MSG_extName__",
            "default_icon": icon_set(TOOLBAR_SIZES),
            "open_at_install": False,
        }
        out["browser_specific_settings"] = {"gecko": {
            "id": GECKO_ID,
            "strict_min_version": MINIMUM_FIREFOX,
            "data_collection_permissions": {"required": ["none"]},
        }}
    out["web_accessible_resources"] = [resource]
    return out


# The actions whose name in the extension is its own, because in a browser the
# action does something else: the program's palette collapses, the extension's
# side panel shows or hides. Their names stand in _locales/en/messages.json.
OWN_NAMES = ("toggle-visibility",)


def messages(actions):
    """The extension's own messages, and the name of every action beside them."""
    out = json.loads((SOURCE / "_locales" / "en" / "messages.json").read_text(encoding="utf-8"))
    for action in actions:
        name = message_name(action["id"])
        if action["id"] in OWN_NAMES:
            if name not in out:
                raise BuildError("messages.json gives %s no name of its own" % action["id"])
            continue
        out[name] = {
            "message": action["name"],
            "description": "The name of a shortcut's action, the same words the program uses.",
        }
    return out


# What the website says about the extension, from what this build writes: the
# oldest browsers, the permissions, and the keys each action gets in each
# browser on each system. A test fails when the file and the build disagree.
SITE_FACTS = ROOT / "web" / "data" / "facts" / "extension.json"
SYSTEMS = ("windows", "linux", "mac")
# A manifest's names of modifiers, as the website writes them on a Mac.
MAC_WORDS = {"MacCtrl": "Control", "Alt": "Option"}


def chord_on(keys, system):
    """The keys a manifest suggests for one system, as the website writes them."""
    chord = keys.get(system, keys.get("default"))
    if chord is None or system != "mac":
        return chord
    words = [MAC_WORDS.get(word, word) for word in chord.split("+")]
    # Option before Command, the order the program's own chords on a Mac have.
    if words[:2] == ["Command", "Option"]:
        words[:2] = ["Option", "Command"]
    return "+".join(words)


def site_facts():
    actions = json.loads(FACTS.read_text(encoding="utf-8"))["actions"]
    names = messages(actions)
    out = {
        "schema": 1,
        "oldest": {"chrome": int(MINIMUM_CHROME), "firefox": int(MINIMUM_FIREFOX.split(".")[0])},
        "permissions": PERMISSIONS,
        "actions": [],
    }
    suggested = {browser: commands(browser, actions) for browser in BROWSERS}
    for action in actions:
        entry = {"id": action["id"], "name": names[message_name(action["id"])]["message"],
                 "own_name": action["id"] in OWN_NAMES}
        for browser in BROWSERS:
            keys = suggested[browser][action["id"]].get("suggested_key", {})
            entry[browser] = {}
            for system in SYSTEMS:
                chord = chord_on(keys, system)
                assigned = chord is not None and (browser != "chrome" or system in CHROME_ASSIGNS_ON)
                entry[browser][system] = {"keys": chord, "assigned": assigned}
                if browser == "firefox" and system != "mac" and action["firefox_instead"] \
                        and action[FIREFOX_KEY[system]] in LETTERS:
                    entry[browser][system]["instead"] = FAMILY + action["firefox_instead"]
        out["actions"].append(entry)
    return out


def design_tokens():
    """The program's design tokens, name to value, in the order `tokens.slint` has them.

    An image has no meaning to a style sheet and is left out.
    """
    tokens = {}
    for line in TOKENS.read_text(encoding="utf-8").splitlines():
        match = TOKEN.match(line)
        if not match or match.group(1) == "image":
            continue
        kind, token, value = match.groups()
        form = TOKEN_VALUE.get(kind)
        if form is None or not form.fullmatch(value):
            raise BuildError("tokens.slint gives %s the %s value %s, which a style sheet cannot take"
                             % (token, kind, value))
        tokens[token] = value
    if "font-mono" not in tokens:
        raise BuildError("tokens.slint names no font-mono")
    return tokens


# The heart before Donate as `heart.slint` draws it for the palette: the box of
# its view, and each step of its outline with the numbers the step takes.
HEART_BOX = re.compile(r"viewbox-(x|y|width|height): (-?[\d.]+);")
HEART_STEP = re.compile(r"\b(MoveTo|LineTo|CubicTo|Close)\s*\{([^}]*)\}")
HEART_NUMBER = re.compile(r"([a-z0-9-]+): (-?[\d.]+);")
HEART_STEPS = {
    "MoveTo": ("M", ("x", "y")),
    "LineTo": ("L", ("x", "y")),
    "CubicTo": ("C", ("control-1-x", "control-1-y", "control-2-x", "control-2-y", "x", "y")),
    "Close": ("Z", ()),
}


def heart_shape(tokens):
    """The heart before Donate as a CSS `path()`: the outline `heart.slint` draws
    for the palette, scaled from the box of its view to the size the tokens
    give it, so the panel draws the one heart the palette draws.
    """
    text = HEART.read_text(encoding="utf-8")
    box = {key: float(value) for key, value in HEART_BOX.findall(text)}
    if sorted(box) != ["height", "width", "x", "y"]:
        raise BuildError("heart.slint names no box for its view")
    size = {}
    for axis in ("width", "height"):
        value = tokens.get("heart-" + axis, "")
        if not value.endswith("px"):
            raise BuildError("tokens.slint gives no heart-%s in px" % axis)
        size[axis] = float(value[:-2])

    def scaled(name, value):
        axis, origin = ("width", box["x"]) if name.endswith("x") else ("height", box["y"])
        return ("%.3f" % ((value - origin) * size[axis] / box[axis])).rstrip("0").rstrip(".")

    steps = []
    for kind, body in HEART_STEP.findall(text):
        letter, names = HEART_STEPS[kind]
        numbers = dict(HEART_NUMBER.findall(body))
        if sorted(numbers) != sorted(names):
            raise BuildError("heart.slint has a %s with %s" % (kind, ", ".join(sorted(numbers))))
        steps.append(" ".join([letter] + [scaled(name, float(numbers[name])) for name in names]))
    if len(steps) < 3 or not steps[0].startswith("M ") or steps[-1] != "Z":
        raise BuildError("heart.slint draws no closed outline")
    return 'path("%s")' % " ".join(steps)


def tokens_css(tokens):
    """The style sheet of the tokens, with the typeface values are shown in.

    The face is declared here, under the family name the dictionary gives it,
    because a variable cannot name a family inside `@font-face`.
    """
    lines = [
        "/* Written by extension/build.py from crates/nkb-gui/ui/tokens.slint, the",
        "   program's design dictionary. Not to be edited: the next build writes it again. */",
        "",
        "@font-face {",
        "  font-family: %s;" % tokens["font-mono"],
        '  src: url("fonts/%s");' % FONT_FILE,
        "}",
        "",
        ":root {",
    ]
    lines += ["  --%s: %s;" % (token, value) for token, value in tokens.items()]
    lines.append("  --heart-shape: %s;" % heart_shape(tokens))
    lines.append("}")
    return "\n".join(lines) + "\n"


def write_text(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(value, f, indent=2, ensure_ascii=False)
        f.write("\n")


def icon_path(size):
    return "%s/icon-%d.png" % (ICON_FOLDER, size)


def icon_set(sizes):
    return {str(size): icon_path(size) for size in sizes}


def png_size(data):
    """Width and height of a PNG, from its header chunk, or None for anything else."""
    if data[:8] != PNG_SIGNATURE or data[12:16] != b"IHDR" or len(data) < 24:
        return None
    return int.from_bytes(data[16:20], "big"), int.from_bytes(data[20:24], "big")


def icons_of(data, sizes=ICON_SIZES):
    """size -> the PNG of an .icns file drawn at that size, the first entry
    of each. An .icns is a sequence of entries, each a four letter type and a
    length that counts its own eight bytes. The ones Apple's iconutil writes
    from 16 px up are PNG files."""
    if data[:4] != b"icns" or int.from_bytes(data[4:8], "big") != len(data):
        raise BuildError("%s is not an .icns file" % ICON_SOURCE.relative_to(ROOT))
    found = {}
    at = 8
    while at + 8 <= len(data):
        length = int.from_bytes(data[at + 4:at + 8], "big")
        if length < 8 or at + length > len(data):
            raise BuildError("%s has an entry that runs past its end" % ICON_SOURCE.relative_to(ROOT))
        body = data[at + 8:at + length]
        measured = png_size(body)
        if measured and measured[0] == measured[1]:
            found.setdefault(measured[0], body)
        at += length
    missing = [size for size in sizes if size not in found]
    if missing:
        raise BuildError("%s has no PNG entry of %s px" % (ICON_SOURCE.relative_to(ROOT),
                                                          ", ".join(map(str, missing))))
    return {size: found[size] for size in sizes}


def assemble(browser, bridge, out):
    actions = json.loads(FACTS.read_text(encoding="utf-8"))["actions"]
    if out.exists():
        shutil.rmtree(out)
    shutil.copytree(SOURCE, out)
    for name, only in ONLY_IN.items():
        if only != browser:
            (out / name).unlink()
    for name in (BRIDGE, MODULE):
        shutil.copy2(bridge / name, out / name)
    write_json(out / "manifest.json", manifest(browser, actions))
    write_json(out / "_locales" / "en" / "messages.json", messages(actions))
    write_text(out / TOKENS_CSS, tokens_css(design_tokens()))
    for name in (FONT_FILE, FONT_LICENCE):
        (out / "fonts").mkdir(exist_ok=True)
        shutil.copy2(FONTS / name, out / "fonts" / name)
    for size, png in icons_of(ICON_SOURCE.read_bytes()).items():
        target = out / icon_path(size)
        target.parent.mkdir(exist_ok=True)
        target.write_bytes(png)


# ---- the check ------------------------------------------------------------------------

def read_leb(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return value, at


def module_imports(data):
    """Every (module, name) the WebAssembly module imports."""
    if data[:4] != b"\0asm":
        raise BuildError("%s is not a WebAssembly module" % MODULE)
    found, at = [], 8
    while at < len(data):
        section = data[at]
        size, at = read_leb(data, at + 1)
        end = at + size
        if section == 2:
            count, at = read_leb(data, at)
            for _ in range(count):
                names = []
                for _ in range(2):
                    length, at = read_leb(data, at)
                    names.append(data[at:at + length].decode("utf-8"))
                    at += length
                kind = data[at]
                at += 1
                found.append(tuple(names))
                if kind == 0:
                    _, at = read_leb(data, at)
                else:
                    # A table, a memory or a global: the bridge imports none,
                    # and a reader that does not know its shape stops here.
                    found.append(("?", "an import of kind %d" % kind))
                    return found
        at = end
    return found


def machine_paths(data):
    """The paths of the machine that built the module which the module carries:
    the folder it was built in, and a crate's source anywhere but under
    `CARGO_HOME_IN_MODULE` - a home folder, and a file a review cannot build
    again byte for byte."""
    problems = []
    for root in sorted({ROOT.as_posix(), str(ROOT)}):
        if root.encode("utf-8") in data:
            problems.append("the module names the folder it was built in, %s" % root)
    kept = {(CARGO_HOME_IN_MODULE + separator).encode("utf-8") for separator in "/\\"}
    for match in CRATE_SOURCE.finditer(data):
        if not any(data[max(0, match.start() - len(prefix)):match.start()] == prefix for prefix in kept):
            around = data[max(0, match.start() - 60):match.end() + 30]
            problems.append("the module names a crate's source from the machine that built it: %s"
                            % around.decode("utf-8", "replace"))
            break
    return problems


def script_parts(text):
    """A script without its comments and with every string emptied, how many of
    its template literals hold an expression, and what its strings hold, each
    with the line it starts on.

    Reads a script that has no regular expression literal: a quote inside one
    would be taken for the start of a string.
    """
    code = []
    expressions = 0
    strings = []
    at = 0
    while at < len(text):
        if text.startswith("//", at):
            end = text.find("\n", at)
            at = len(text) if end < 0 else end
        elif text.startswith("/*", at):
            end = text.find("*/", at + 2)
            at = len(text) if end < 0 else end + 2
        elif text[at] in "\"'`":
            quote = text[at]
            end = at + 1
            while end < len(text) and text[end] != quote:
                if text[end] == "\\":
                    end += 1
                elif quote == "`" and text.startswith("${", end):
                    expressions += 1
                end += 1
            code.append(quote * 2)
            strings.append((text.count("\n", 0, at) + 1, text[at + 1:end]))
            at = end + 1
        else:
            code.append(text[at])
            at += 1
    return "".join(code), expressions, strings


def script_code(text):
    """A script without its comments and with every string emptied, and how many
    of its template literals hold an expression."""
    code, expressions, _ = script_parts(text)
    return code, expressions


def page_script_problems(folder):
    """What the page scripts in `folder` reach that the list does not hold."""
    problems = []
    used = set()
    for name in PAGE_SCRIPTS:
        path = folder / name
        if not path.exists():
            problems.append("%s is missing" % name)
            continue
        code, expressions = script_code(path.read_text(encoding="utf-8"))
        if expressions:
            problems.append("%s builds a template with an expression in it" % name)
        for pattern, what in ((COMPUTED_MEMBER, "a member by a computed name"),
                              (TAKEN_APART, "members by taking an object apart"),
                              (UNSEEN_REACH, None)):
            for match in pattern.finditer(code):
                problems.append("%s reaches %s" % (name, what or repr(match.group(1))))
        if NAVIGATOR.search(code):
            problems.append("%s reaches navigator" % name)
        used.update(MEMBER.findall(code))
    for member in sorted(used - PAGE_MEMBERS):
        problems.append("a page script reaches .%s, which PAGE_MEMBERS does not list" % member)
    for member in sorted(PAGE_MEMBERS - used):
        problems.append("PAGE_MEMBERS lists .%s, which no page script reaches" % member)
    return problems


def style_problems(folder):
    """What the extension's style sheets and pages write by hand that the dictionary names.

    The look is data in one place (`tokens.slint`): a style sheet names a token
    and never a colour or a length, names only tokens there are, loads only the
    extension's own files, and nothing sets a style on an element, where no
    style sheet guard would read it.
    """
    problems = []
    tokens = folder / TOKENS_CSS
    if not tokens.exists():
        return ["%s is missing" % TOKENS_CSS]
    known = set(re.findall(r"^\s*--([\w-]+):", tokens.read_text(encoding="utf-8"), re.M))
    for name in (FONT_FILE, FONT_LICENCE):
        if not (folder / "fonts" / name).exists():
            problems.append("fonts/%s is missing" % name)
    for path in sorted(folder.rglob("*")):
        name = path.relative_to(folder).as_posix()
        if path.suffix == ".css":
            text = re.sub(r"/\*.*?\*/", "", path.read_text(encoding="utf-8"), flags=re.S)
            if name != TOKENS_CSS:
                for match in RAW_STYLE.finditer(text):
                    problems.append("%s writes %s instead of naming a token" % (name, match.group(0)))
            for token in TOKEN_USE.findall(text):
                if token not in known:
                    problems.append("%s names --%s, which tokens.slint does not give" % (name, token))
            for source in STYLE_URL.findall(text):
                if ":" in source or source.startswith("/"):
                    problems.append("%s loads %s" % (name, source))
        elif path.suffix in (".js", ".html") and name != BRIDGE:
            text = path.read_text(encoding="utf-8")
            code = script_code(text)[0] if path.suffix == ".js" else text
            found = [match.group(0) for match in INLINE_STYLE.finditer(code)]
            found += [match.group(0) for match in STYLE_ATTRIBUTE.finditer(text)]
            for what in found:
                problems.append("%s sets a style on an element (%s)" % (name, what))
    return problems


def words_problems(folder):
    """The words for a person that a script or a page of the extension holds itself.

    Every word a person reads goes through a translation key (`D209` pkt 17): a
    sentence of the module's words in Rust, or a message in `_locales` that a
    script asks for with `getMessage`. So a script holds no sentence and no word
    that starts with a capital letter, and a page holds no text but the
    product's name in its title. A string of words that are all classes of the
    style sheet, or hyphenated names, is a list of classes for an element, not
    words. Blind, said plainly: a lone lower-case word ("copy") reads like a
    name the code uses and passes, and so would a sentence made only of class
    names.
    """
    problems = []
    used = set()
    style = folder / "panel.css"
    classes = set(CSS_CLASS.findall(style.read_text(encoding="utf-8"))) if style.exists() else set()
    for path in sorted(folder.rglob("*")):
        name = path.relative_to(folder).as_posix()
        if path.suffix == ".js" and name != BRIDGE:
            for line, held in script_parts(path.read_text(encoding="utf-8"))[2]:
                if held in NOT_FOR_PEOPLE:
                    used.add(held)
                    continue
                words = TEMPLATE_PART.sub(" ", held).replace(",", " ").split()
                if len(words) > 1 and all(w in classes or CLASS_LIKE.fullmatch(w) for w in words):
                    continue
                if len(words) > 1 or CAPITAL_WORD.match(held):
                    problems.append("%s:%d holds the words %r - a person reads them through a key"
                                    % (name, line, held))
        elif path.suffix == ".html":
            text = re.sub(r"<!--.*?-->", "", path.read_text(encoding="utf-8"), flags=re.S)
            text = text.replace("<title>%s</title>" % PRODUCT, "")
            for held in re.findall(r">([^<]*)<", text):
                if held.strip():
                    problems.append("%s holds the text %r - a person reads it through a key"
                                    % (name, held.strip()))
    for held in sorted(set(NOT_FOR_PEOPLE) - used):
        problems.append("NOT_FOR_PEOPLE lists %r, which no script holds" % held)
    return problems


def manifest_problems(browser, found):
    """What the manifest asks for past what this browser's extension may have."""
    problems = []
    if sorted(found.get("permissions", [])) != sorted(PERMISSIONS[browser]):
        problems.append("manifest.json asks for %r" % found.get("permissions"))
    for key in ("host_permissions", "optional_host_permissions", "optional_permissions",
                "content_scripts", "externally_connectable", "update_url"):
        if key in found:
            problems.append("manifest.json has %s" % key)
    if found.get("content_security_policy") != {"extension_pages": CONTENT_SECURITY_POLICY}:
        problems.append("manifest.json has another content_security_policy")
    shared = [r.get("resources") for r in found.get("web_accessible_resources", [])]
    if shared != [[MODULE]]:
        problems.append("manifest.json lets pages read %r" % shared)
    if browser == "chrome":
        problems.extend(chrome_shortcut_problems(found))
    return problems


def chrome_shortcut_problems(found):
    """The suggested shortcuts Chrome would refuse the whole manifest for."""
    suggested = [c["suggested_key"] for c in found.get("commands", {}).values() if "suggested_key" in c]
    problems = []
    if len(suggested) > CHROME_LIMIT:
        problems.append("Chrome refuses a manifest with %d suggested shortcuts" % len(suggested))
    for chord in (chord for keys in suggested for chord in keys.values()):
        if CONTROL_WITH_ALT.search(chord):
            problems.append("Chrome refuses the whole manifest for %s" % chord)
    return problems


def reach_problems(name, text):
    """What the script or the page `name` reaches past what is registered for
    it: the network, a page of the browser's, another script, the clipboard."""
    problems = ["%s names %r" % (name, match.group(0)) for match in NO_NETWORK.finditer(text)]
    calls = len(re.findall(r"\bfetch\s*\(", text))
    if calls != FETCHES.get(name, 0):
        problems.append("%s calls fetch %d times, and %d are registered"
                        % (name, calls, FETCHES.get(name, 0)))
    opened = len(TAB_CALL.findall(text))
    if opened != TABS_OPENED.get(name, 0):
        problems.append("%s opens a tab %d times, and %d are registered"
                        % (name, opened, TABS_OPENED.get(name, 0)))
    problems.extend("%s reads the clipboard with %r" % (name, match.group(0))
                    for match in CLIPBOARD_READ.finditer(text))
    pasted = len(PASTE_DATA.findall(text))
    if pasted != PASTES.get(name, 0):
        problems.append("%s reads a paste %d times, and %d are registered"
                        % (name, pasted, PASTES.get(name, 0)))
    imports = IMPORT_CALL.findall(text)
    if imports != IMPORTS.get(name, []):
        problems.append("%s loads %r with importScripts, and %r is registered"
                        % (name, imports, IMPORTS.get(name, [])))
    if len(IMPORT_WORD.findall(text)) != len(imports) + len(IMPORT_TEST.findall(text)):
        problems.append("%s names importScripts other than to load the bridge" % name)
    return problems


def import_problems(folder):
    """What the scripts load with `import` past the extension's own files."""
    problems = []
    for path in sorted(folder.rglob("*.js")):
        name, text = path.relative_to(folder).as_posix(), path.read_text(encoding="utf-8")
        if name == BRIDGE:
            # Not this repository's script, and not read as one: it only must
            # not load another.
            if DYNAMIC_IMPORT.search(text):
                problems.append("%s loads a script with import()" % name)
            continue
        sources = STATIC_IMPORT.findall(text)
        if len(MODULE_WORDS.findall(script_code(text)[0])) != len(sources):
            problems.append("%s loads a script other than with import ... from" % name)
        for source in sources:
            target = (path.parent / source).resolve()
            if not source.startswith(("./", "../")) or not target.is_relative_to(folder.resolve()) \
                    or not target.is_file():
                problems.append("%s imports %s, which is no file of the extension" % (name, source))
    return problems


def page_load_problems(name, text):
    """What the page `name` loads from anywhere but the extension itself."""
    sources = re.findall(r"""(?:src|href)\s*=\s*["']?([^"'\s>]+)""", text)
    return ["%s loads %s" % (name, source) for source in sources
            if ":" in source or source.startswith("/")]


def fetch_problems(folder):
    """The scripts that fetch something other than the module's file."""
    problems = []
    for name in sorted(FETCHES):
        script = folder / name
        if name == BRIDGE or not script.exists():
            continue
        text = script.read_text(encoding="utf-8")
        if not MODULE_FETCH.search(text) or MODULE_FILE_NAME.findall(text) != [MODULE]:
            problems.append("%s fetches something other than the module's file" % name)
    return problems


def module_problems(module):
    """What the WebAssembly module imports past its bridge, and what it names
    of the machine that built it."""
    if not module.exists():
        return ["%s is missing" % module.name]
    data = module.read_bytes()
    problems = ["the module imports %s from %s" % (what, where) for where, what in module_imports(data)
                if where != "./%s.js" % module.stem or not MODULE_IMPORTS.fullmatch(what)]
    return problems + machine_paths(data)


def verify(browser, folder):
    """What stops this folder from shipping, one sentence each. Empty when nothing does.

    The promise in the extension's description - nothing it reads leaves the
    browser - is checked here on the files as they ship.
    """
    found = json.loads((folder / "manifest.json").read_text(encoding="utf-8"))
    problems = manifest_problems(browser, found)
    for path in sorted(folder.rglob("*")):
        if path.suffix in (".js", ".html"):
            name, text = path.relative_to(folder).as_posix(), path.read_text(encoding="utf-8")
            problems.extend(reach_problems(name, text))
            if path.suffix == ".html":
                problems.extend(page_load_problems(name, text))
    problems.extend(import_problems(folder))
    problems.extend(fetch_problems(folder))
    problems.extend(module_problems(folder / MODULE))
    problems.extend(icon_problems(found, folder))
    problems.extend(page_script_problems(folder))
    problems.extend(style_problems(folder))
    problems.extend(words_problems(folder))
    return problems


def icon_problems(found, folder):
    """Every icon the manifest names is in the folder, a PNG of the size it is
    named for - a store shows a missing one as a blank square."""
    named = [found.get("icons") or {}]
    for key in ("action", "sidebar_action"):
        named.append((found.get(key) or {}).get("default_icon") or {})
    problems = [] if str(max(ICON_SIZES)) in named[0] else ["manifest.json names no %d px icon" % max(ICON_SIZES)]
    for icons in named:
        for size, where in sorted(icons.items()):
            path = folder / where
            measured = png_size(path.read_bytes()) if path.is_file() else None
            if measured != (int(size), int(size)):
                problems.append("manifest.json names %s as the %s px icon, and it is %s"
                                % (where, size, "missing" if not path.is_file() else "not a PNG of that size"))
    return problems


# ---- the command ----------------------------------------------------------------------

def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--out", type=Path, default=ROOT / "target" / "extension",
                        help="where the two folders go (default: target/extension)")
    parser.add_argument("--module", type=Path,
                        help="a folder that already holds nkb_web.js and nkb_web_bg.wasm")
    parser.add_argument("--site-facts", action="store_true",
                        help="only write what the website says about the extension, %s"
                        % SITE_FACTS.relative_to(ROOT).as_posix())
    args = parser.parse_args(argv)
    if args.site_facts:
        write_json(SITE_FACTS, site_facts())
        print("wrote %s" % SITE_FACTS.relative_to(ROOT).as_posix())
        return 0
    try:
        bridge = args.module or build_module(args.out / "module")
        failed = False
        for browser in BROWSERS:
            folder = args.out / browser
            assemble(browser, bridge, folder)
            problems = verify(browser, folder)
            for problem in problems:
                print("%s: %s" % (browser, problem), file=sys.stderr)
            failed = failed or bool(problems)
            size = (folder / MODULE).stat().st_size
            print("%s: %s (module %d KB)" % (browser, folder, size // 1024))
    except BuildError as error:
        print(error, file=sys.stderr)
        return 2
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
