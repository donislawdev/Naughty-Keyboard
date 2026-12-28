#!/usr/bin/env python3
"""Holds the website's translations to the English they were made from.

English and Polish have every page (`whole` in web/hugo.toml). The other
languages have the pages listed there in `everywhere`, and nobody who changes
an English page reads all of them. So each translated page and each word of
the site's interface says which English it was made from, as the first twelve
characters of a SHA-256: `source` in the front matter of a page, `hash` beside
a word in `web/i18n/<language>.toml`. When the English changes, this names
every translation to go over, and none of them can quietly go on saying what is
no longer true.

It also compares what does not depend on the language: the links, the
shortcodes, the blocks of code, the names in code type, the headings, and the
places in a word that a number goes into. A link lost in a language nobody here
reads would otherwise stay lost.

What it cannot see: whether a translation is right, or reads well.

What the program itself says (`web/data/translations/`) is held by the build of
the site, in layouts/_partials/translated.html.

Usage:
    python .github/scripts/site_translations.py
    python .github/scripts/site_translations.py --stamp /docs/ai-assistants tool_clear

The second line writes the present English into the translations of a page or of
a word, in every language, once somebody has gone over them.
"""
from __future__ import annotations

import argparse
import hashlib
import re
import sys
import tomllib
from collections import Counter
from collections.abc import Iterator
from pathlib import Path

WEB = Path(__file__).resolve().parents[2] / "web"
#: The front matter whose value is not words: a translation keeps it as it is.
KEPT = {"webTool", "cards", "toolCards", "ref", "chord", "examples", "page", "terminal", "terminal_title"}
#: The front matter a translation may have or leave out: its address, and the
#: short forms of its title.
OWN = {"url", "slug", "source", "linkTitle", "seoTitle"}
#: The forms a word can take with a number, in the order of the CLDR.
FORMS = ("zero", "one", "two", "few", "many", "other")

FENCE = re.compile(r"^```.*?^```$", re.MULTILINE | re.DOTALL)
SHORTCODE = re.compile(r"\{\{<.*?>\}\}")
LINK = re.compile(r"\]\(([^)\s]+)\)")
CODE = re.compile(r"`[^`\n]+`")
HEADING = re.compile(r"^(#{2,6}) ", re.MULTILINE)
HOLE = re.compile(r"\{\{\s*\.(\w+)\s*\}\}")


def digest(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()[:12]


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8").replace("\r\n", "\n")


def write(path: Path, text: str) -> None:
    with path.open("w", encoding="utf-8", newline="\n") as file:
        file.write(text)


class Translations:
    """The website's sources: the languages, and the pages each has to have."""

    def __init__(self, web: Path) -> None:
        self.web = web
        config = tomllib.loads(read(web / "hugo.toml"))
        self.pages: list[str] = config["params"]["everywhere"]
        self.languages = [k for k, v in config["languages"].items() if not v.get("params", {}).get("whole")]

    def file_of(self, page: str) -> str:
        """The file of a page under `content/<language>/`: a section has an `_index.md`."""
        name = page.strip("/")
        if (self.web / "content" / "en" / name / "_index.md").is_file():
            return f"{name}/_index.md".lstrip("/")
        return f"{name}.md"

    def english(self, page: str) -> str:
        return read(self.web / "content" / "en" / self.file_of(page))

    def words(self, language: str) -> dict[str, dict[str, str]]:
        path = self.web / "i18n" / f"{language}.toml"
        return tomllib.loads(read(path)) if path.is_file() else {}


def forms(word: dict[str, str]) -> str:
    """A word in all its forms, as one text a digest is made of."""
    return "\n".join(f"{form}={word[form]}" for form in FORMS if form in word)


def split(text: str) -> tuple[str, str]:
    """The front matter of a page, and what follows it."""
    fence = text[:3]
    front, _, body = text[4:].partition(f"\n{fence}\n")
    return front, body


def yaml_front(front: str) -> dict[str, object]:
    """The front matter of a page as Hugo's YAML has it here: one level of keys, and a list under some."""
    found: dict[str, object] = {}
    key = ""
    for line in front.split("\n"):
        if line.startswith("  - "):
            found[key] = [*(found[key] or []), line[4:].strip()]
        elif ":" in line:
            key, _, value = line.partition(":")
            found[key] = value.strip().strip('"')
    return found


def front_of(text: str) -> dict[str, object]:
    front, _ = split(text)
    return tomllib.loads(front) if text.startswith("+++") else yaml_front(front)


def leaves(value: object, at: str = "") -> Iterator[tuple[str, object]]:
    """Every value of a front matter with the way to it, so that two of them can be compared."""
    if isinstance(value, dict):
        for key, inner in value.items():
            if key in KEPT:
                yield f"{at}.{key}".lstrip("."), inner
            else:
                yield from leaves(inner, f"{at}.{key}")
    elif isinstance(value, list):
        for place, inner in enumerate(value):
            yield from leaves(inner, f"{at}[{place}]")
    else:
        yield at.lstrip("."), None


def front_problems(english: str, own: str) -> list[str]:
    """What a translation has to keep in its front matter, and has not."""
    there, here = (dict(leaves({k: v for k, v in front_of(text).items() if k not in OWN})) for text in (english, own))
    found = [f"has no {name}" for name in there if name not in here]
    found += [f"has {name}, which the English has not" for name in here if name not in there]
    return found + [f"has another {name}: {here[name]!r}" for name in there if name in here and here[name] != there[name]]


def body_problems(english: str, own: str) -> list[str]:
    """What a translation has to keep in its text, and has not."""
    found = []
    there, here = split(english)[1], split(own)[1]
    if FENCE.findall(there) != FENCE.findall(here):
        found.append("has other blocks of code")
    there, here = FENCE.sub("", there), FENCE.sub("", here)
    if HEADING.findall(there) != HEADING.findall(here):
        found.append(f"has {len(HEADING.findall(here))} headings, and the English {len(HEADING.findall(there))}")
    for what, pattern in (("link", LINK), ("shortcode", SHORTCODE)):
        left, right = Counter(pattern.findall(there)), Counter(pattern.findall(here))
        found += [f"lacks the {what} {one}" for one in left - right]
        found += [f"has the {what} {one}, which the English has not" for one in right - left]
    left, right = set(CODE.findall(there)), set(CODE.findall(here))
    found += [f"lacks {one}" for one in sorted(left - right)]
    return found + [f"has {one}, which the English has not" for one in sorted(right - left)]


def page_problems(site: Translations, language: str) -> list[str]:
    folder = site.web / "content" / language
    wanted = {site.file_of(page): page for page in site.pages}
    there = {path.relative_to(folder).as_posix() for path in folder.rglob("*.md")}
    found = [f"{language}: there is no {page}" for file, page in wanted.items() if file not in there]
    found += [f"{language}: {file} is not a page of `everywhere` in hugo.toml" for file in sorted(there - set(wanted))]
    for file, page in wanted.items():
        if file not in there:
            continue
        english, own = site.english(page), read(folder / file)
        problems = front_problems(english, own) + body_problems(english, own)
        if front_of(own).get("source") != digest(english):
            problems.append("was made from other English: go over it, then --stamp " + page)
        found += [f"{language}: {page} {problem}" for problem in problems]
    return found


def word_problems(site: Translations, language: str) -> list[str]:
    english, own = site.words("en"), site.words(language)
    # Hugo stops at a word a language lacks, and not at a language without a file: it writes English.
    found = [] if own else [f"{language}: there is no i18n/{language}.toml"]
    for key, word in own.items():
        if key not in english:
            found.append(f"{language}: the word {key} is not one the site has")
            continue
        holes = set(HOLE.findall(forms(english[key])))
        for form in FORMS:
            if form in word and not set(HOLE.findall(word[form])) <= holes:
                found.append(f"{language}: the word {key} ({form}) asks for something the English has not")
        if set(HOLE.findall(word.get("other", ""))) != holes:
            found.append(f"{language}: the word {key} does not say everything the English says")
        if word.get("hash") != digest(forms(english[key])):
            found.append(f"{language}: the word {key} was made from other English: go over it, then --stamp {key}")
    return found


def check(web: Path) -> list[str]:
    site = Translations(web)
    return [p for language in site.languages for p in page_problems(site, language) + word_problems(site, language)]


def stamp_page(path: Path, english: str) -> None:
    text = read(path)
    toml = text.startswith("+++")
    line = f'source = "{digest(english)}"' if toml else f'source: "{digest(english)}"'
    front, body = split(text)
    if re.search(r"^source\b.*$", front, re.MULTILINE):
        front = re.sub(r"^source\b.*$", line, front, count=1, flags=re.MULTILINE)
    else:
        front = f"{line}\n{front}" if toml else f"{front}\n{line}"
    write(path, f"{text[:3]}\n{front}\n{text[:3]}\n{body}")


def stamp_word(path: Path, key: str, english: dict[str, str]) -> None:
    lines = read(path).split("\n")
    at = lines.index(f"[{key}]")
    if lines[at + 1].startswith("hash"):
        del lines[at + 1]
    lines.insert(at + 1, f'hash = "{digest(forms(english))}"')
    write(path, "\n".join(lines))


def stamp(web: Path, names: list[str]) -> list[str]:
    """Writes the present English into the translations of each named page or word. Returns what it could not."""
    site = Translations(web)
    missed = []
    for name in names:
        for language in site.languages:
            if name in site.pages:
                path = site.web / "content" / language / site.file_of(name)
                if path.is_file():
                    stamp_page(path, site.english(name))
                    continue
            elif name in site.words(language):
                stamp_word(site.web / "i18n" / f"{language}.toml", name, site.words("en")[name])
                continue
            missed.append(f"{language}: there is no {name} to stamp")
    return missed


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--web", type=Path, default=WEB, help="the folder of the website's sources")
    parser.add_argument("--stamp", nargs="+", metavar="NAME", help="a page such as /download, or a word such as tool_clear")
    args = parser.parse_args(argv)
    found = stamp(args.web, args.stamp) if args.stamp else check(args.web)
    if found:
        print(f"translations: {len(found)} problems")
        for problem in found:
            print(f"  {problem}")
        return 1
    site = Translations(args.web)
    print(f"translations: {len(site.languages)} languages of {len(site.pages)} pages, no problems")
    return 0


if __name__ == "__main__":
    sys.exit(main())
