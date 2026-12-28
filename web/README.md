# The project website

The source of `naughtykeyboard.donislawdev.com`, built with [Hugo](https://gohugo.io/). It is the
documentation and the catalogue in English and in Polish, and the pages people look for in their own
language, the online tools among them, in twenty more.

## What it may say

Only what is true of the program. Everything the program can say about itself, the site reads from
the program and never writes by hand:

| What | From | Kept true by |
|---|---|---|
| every pack and every value, with what the palette shows for it | `data/facts/catalogue.json` | `cargo test -p nkb-cli --test site_facts` |
| every command, option, format and exit code its help names, and the help word for word | `data/facts/cli.json` | the same test |
| every exit code | `data/facts/exit-codes.json` | `cargo test -p nkb-cli the_site_lists_every_exit_code` |
| every shortcut, its default chord and whether it works | `data/facts/shortcuts.json` | `cargo test -p nkb-gui --test site_facts` |
| the browser extension's oldest browsers, its permissions and the chords it asks each browser for | `data/facts/extension.json` | `python -m unittest discover -s extension/tests -p test_build.py`, from the repository's root |
| the six archives of the programs | `../.github/release/archives.toml`, mounted | the release reads the same file |
| the fingerprints of the signing certificates | `../.github/release/codesign.toml`, mounted | the signing and the release check pin them there |
| the commands that check a download | the `verify-commands` block of `../README.md` | the release notes and the release check run the same block |
| the oldest Rust a build from source needs | `../Cargo.toml`, mounted | the workspace itself |

When the program changes, those tests fail until the facts are written again:

```
NKB_WRITE_SITE=1 cargo test -p nkb-cli --test site_facts
NKB_WRITE_SITE=1 cargo test -p nkb-cli the_site_lists_every_exit_code
NKB_WRITE_SITE=1 cargo test -p nkb-gui --test site_facts
python extension/build.py --site-facts
```

Then look at the site's diff before committing it.

## Building it

```
python web/build_tools.py
cd web
hugo --printI18nWarnings --panicOnWarning
python ../.github/scripts/site_check.py public --config hugo.toml
```

The first line builds what the tools on the pages run (below), and needs the WebAssembly target of
Rust and the `wasm-bindgen` of `Cargo.lock`, as the browser extension does (`extension/README.md`).

The version of Hugo is the one `.github/workflows/site.yml` pins with its digest. The build refuses,
rather than writing a page with a hole in it, when a page links to a path with no page, a page names
a value or an option the program does not have, a language file lacks a word, or a translation was
made from English the program no longer says. `site_check.py` then reads every page it wrote: one
`h1`, title and description lengths, canonical addresses, `hreflang` that names back, the sitemap,
every internal link and fragment, nothing loaded from another host, and no script outside a page with
a tool.

## The tools on the pages

A page whose front matter names a `webTool` gets one script, and the shortcode `web-tool` puts the
tool on it. What a tool answers is decided by the program's own code: `crates/nkb-site`, compiled to
WebAssembly by `build_tools.py` into `target/site-tools/`, which `hugo.toml` mounts. The scripts in
`assets/js/` only read the boxes and draw the answer, and the words are in `i18n/` like the rest.

Each such page promises that the text is not sent anywhere. The browser keeps that promise, not only
our script: the page carries a Content-Security-Policy that allows no connection, `site_check.py`
refuses a page with a script and any other policy, and a test uses every tool in Chrome and in Firefox
and tries to send a text from it:

```
python web/tests/tools.py web/public
```

## Languages

English is served at the root and every other language under its own prefix, with its paths
translated where the language is written in the Latin alphabet and kept in English where it is not.

English and Polish have every page: `whole` in `hugo.toml`. The other twenty languages have the pages
listed there in `everywhere`, the ones people look for in their own language, and nothing else. A link
from them to any other page opens the English one and carries a small `EN` mark. An English page is
never served under another language's address: that is a duplicate to a search engine.

A language lives in three places, and its words may live nowhere else (a test in `nkb-core` holds
that line):

- `content/<language>/`, its pages,
- `i18n/<language>.toml`, the words of the site's interface, with every plural form the language has,
- `data/translations/<language>/`, its translations of what the program says.

Each translation of a sentence of the program carries `source`, the first twelve characters of the
SHA-256 of the English it was made from. When the program changes that sentence, the build stops and
names the new digest, to be written once the translation has been checked against the new English.

In the twenty shorter languages the pages and the words of the interface carry the same digest of the
English page or word they were made from. After a change to an English page of `everywhere`,

```
python .github/scripts/site_translations.py
```

names every translation to go over, and also a link, a block of code or a name in code type that a
translation lost. Once a page is right in every language, `--stamp /download` writes the new digest
into all of them. The site is not published while a translation is behind the English.

A new page goes into `everywhere` only when people look for it in most languages, because it is then
written, and kept true, twenty times. A new language takes:

1. an entry under `[languages]` in `hugo.toml`,
2. its three places above, with the same file names under `content/<language>/` as under
   `content/en/` (that is how Hugo pairs a page with its translations), a `url` where the path is
   translated, and in `data/translations/` one file, `packs.toml`, with the values those pages show,
3. `site_translations.py`, a build and `site_check.py`.

The words of the program, its help and its output stay English on every page, because that is what
the program prints.

## Publishing

`.github/workflows/site.yml` builds and checks the site on every pull request and publishes nothing
there. It publishes after CI has passed on `main`, for the commit CI passed on, so a page never goes
up while the tests that compare its facts with the program are red. Starting the workflow by hand
from `main` publishes `main` again. GitHub Pages serves the site from the address in its settings,
and `static/CNAME` holds the same address.
