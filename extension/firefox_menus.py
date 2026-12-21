#!/usr/bin/env python3
r"""Writes the letters that open Firefox's menus, language by language, as a Rust table.

On Windows and Linux `Alt+Shift` and the letter of a menu opens that menu, and
the shortcut of an extension on the same keys never fires, although the browser
lists it as set. The letters belong to the browser's language: `N` is free in
English and opens the Tools menu in Polish. So the extension carries this table
and asks it which of its shortcuts a menu takes
(crates/nkb-web/src/firefox_keys.rs).

Where the letters come from: the text of Firefox's menu bar, `menubar.ftl`, in
every language of https://github.com/mozilla-l10n/firefox-l10n, and the English
one from Firefox itself (`browser/locales/en-US/browser/menubar.ftl` in its
source, `localization/en-US/browser/menubar.ftl` in the `browser/omni.ja` of an
installed one). Both are under the Mozilla Public License 2.0.

A menu a language does not translate has the English letter, because that is the
text Firefox shows. The Profiles menu counts like the others: an ordinary
profile shows it, and only the profile a test driver makes hides it (measured
with Firefox 162 on 2026-12-21). A letter outside A to Z is left out: no
shortcut of an extension can be on it.

Usage:
  git clone --depth 1 https://github.com/mozilla-l10n/firefox-l10n
  put the English text into it as en-US/browser/browser/menubar.ftl
  python extension/firefox_menus.py --l10n firefox-l10n \
    --of "https://github.com/mozilla-l10n/firefox-l10n at COMMIT of DATE, and Firefox VERSION for English"
"""
import argparse
import re
import sys
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = ROOT / "crates" / "nkb-web" / "src" / "firefox_keys" / "menus.rs"

# The menus of the menu bar, by the names their texts have.
MENUS = ("menu-file", "menu-edit", "menu-view", "menu-history", "menu-bookmarks-menu",
         "menu-profiles-menu", "menu-tools", "menu-help")
HEAD = re.compile(r"([a-zA-Z][\w-]*) =")
ACCESS_KEY = re.compile(r"\s+\.accesskey = (\S)\s*$")

HEADER = """//! Generated from the menu bar texts of Firefox by `extension/firefox_menus.py`,
//! never by hand: the letters that open a menu with `Alt+Shift` on Windows and
//! Linux, for each language Firefox is translated into.
//!
%s

pub(super) const MENUS: [(&str, &str); %d] = [
"""


def access_keys(text):
    """Each menu of the bar that `text` gives an access key, with the key."""
    found, name = {}, None
    for line in text.splitlines():
        head = HEAD.match(line)
        if head:
            name = head.group(1)
        elif name in MENUS and name not in found:
            key = ACCESS_KEY.match(line)
            if key:
                found[name] = key.group(1)
    return found


def letters(keys, english):
    """The letters A to Z that open a menu, in order, a missing menu in English."""
    all_of = {keys.get(menu, english[menu]).upper() for menu in MENUS}
    return "".join(sorted(key for key in all_of if re.fullmatch("[A-Z]", key)))


def table(l10n):
    """Every language with its letters, in the order of the languages' tags."""
    keys = {path.parts[-4]: access_keys(path.read_text(encoding="utf-8"))
            for path in l10n.glob("*/browser/browser/menubar.ftl")}
    english = keys.get("en-US", {})
    missing = [menu for menu in MENUS if menu not in english]
    if missing:
        raise SystemExit("the English menu bar, en-US/browser/browser/menubar.ftl, "
                         "has no access key for: " + ", ".join(missing))
    return sorted((language, letters(of, english)) for language, of in keys.items())


def source(rows, of):
    # An address stands in angle brackets, which rustdoc makes a link of.
    said = re.sub(r"(https://\S+)", r"<\1>", "Source: %s." % of)
    out = HEADER % (textwrap.fill(said, 79, initial_indent="//! ", subsequent_indent="//! ",
                                  break_long_words=False, break_on_hyphens=False), len(rows))
    out += "".join('    ("%s", "%s"),\n' % row for row in rows)
    return out + "];\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--l10n", type=Path, required=True,
                        help="a clone of firefox-l10n, with Firefox's English text put into it")
    parser.add_argument("--of", required=True, help="what the two are, for the table's first lines")
    args = parser.parse_args()
    rows = table(args.l10n)
    if len(rows) < 100:
        raise SystemExit("only %d languages under %s - is it a clone of firefox-l10n?" % (len(rows), args.l10n))
    TABLE.parent.mkdir(parents=True, exist_ok=True)
    TABLE.write_bytes(source(rows, args.of).encode("utf-8"))
    print("%d languages written to %s" % (len(rows), TABLE.relative_to(ROOT)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
