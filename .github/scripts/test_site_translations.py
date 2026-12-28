"""The check of the website's translations, proved on a small site written for it.

Every test breaks one thing in translations that pass, and expects that one
thing to be named.
"""
from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

import site_translations

CONFIG = """
[params]
everywhere = ["/", "/tools", "/docs/helper"]
[languages.en.params]
whole = true
[languages.pl.params]
whole = true
[languages.de]
label = "Deutsch"
"""
HOME = """+++
title = "{title}"
[hero]
lead = "{lead}"
rows = [
  {{ ref = "pack/value", says = "{says}" }},
]
+++
"""
TOOLS = """---
title: {title}
cards:
  - /docs/helper
---
"""
HELPER = """---
title: {title}
webTool: hidden
---

{{{{< web-tool >}}}}

## {heading}

{text} [x](/tools/), `code`.

```console
$ nkb packs
```
"""
WORDS = """
[clear]
other = "{clear}"

[found]
one = "{{{{ .n }}}} {one}"
other = "{{{{ .n }}}} {other}"
"""


class Fixture(unittest.TestCase):
    """Three English pages and two words, and all of them in German."""

    def setUp(self) -> None:
        self.directory = tempfile.TemporaryDirectory()
        self.web = Path(self.directory.name)
        self.write("hugo.toml", CONFIG)
        self.write("content/en/_index.md", HOME.format(title="Home", lead="Words", says="breaks"))
        self.write("content/en/tools/_index.md", TOOLS.format(title="Tools"))
        self.write("content/en/docs/helper.md", HELPER.format(title="Helper", heading="Why", text="See"))
        self.write("content/en/docs/more.md", TOOLS.format(title="Only in English and Polish"))
        self.write("i18n/en.toml", WORDS.format(clear="Clear", one="sign", other="signs"))
        self.write("content/de/_index.md", HOME.format(title="Start", lead="Worte", says="bricht"))
        self.write("content/de/tools/_index.md", TOOLS.format(title="Werkzeuge"))
        self.write("content/de/docs/helper.md", HELPER.format(title="Helfer", heading="Warum", text="Siehe"))
        self.write("i18n/de.toml", WORDS.format(clear="Leeren", one="Zeichen", other="Zeichen"))
        self.assertEqual(site_translations.stamp(self.web, ["/", "/tools", "/docs/helper", "clear", "found"]), [])

    def tearDown(self) -> None:
        self.directory.cleanup()

    def write(self, name: str, text: str) -> None:
        path = self.web / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")

    def change(self, name: str, old: str, new: str) -> None:
        text = (self.web / name).read_text(encoding="utf-8")
        self.assertIn(old, text)
        self.write(name, text.replace(old, new))

    def assert_named(self, *words: str) -> None:
        found = site_translations.check(self.web)
        self.assertEqual(len(found), len(words), found)
        for said, word in zip(found, words):
            self.assertIn(word, said)


class TheCheck(Fixture):
    def test_translations_of_the_present_english_pass(self) -> None:
        self.assert_named()

    def test_a_changed_english_page_names_its_translation_until_it_is_stamped(self) -> None:
        self.change("content/en/docs/helper.md", "See", "Look at")
        self.assert_named("de: /docs/helper was made from other English")
        self.assertEqual(site_translations.stamp(self.web, ["/docs/helper"]), [])
        self.assert_named()

    def test_a_changed_english_word_names_its_translation_until_it_is_stamped(self) -> None:
        self.change("i18n/en.toml", '"Clear"', '"Empty"')
        self.assert_named("de: the word clear was made from other English")
        self.assertEqual(site_translations.stamp(self.web, ["clear"]), [])
        self.assert_named()

    def test_line_ends_of_windows_change_nothing(self) -> None:
        path = self.web / "content/en/docs/helper.md"
        path.write_bytes(path.read_bytes().replace(b"\n", b"\r\n"))
        self.assert_named()

    def test_a_missing_page_is_named(self) -> None:
        (self.web / "content/de/tools/_index.md").unlink()
        self.assert_named("de: there is no /tools")

    def test_a_page_no_language_has_to_have_is_named(self) -> None:
        self.write("content/de/docs/more.md", TOOLS.format(title="Mehr"))
        self.assert_named("de: docs/more.md is not a page of `everywhere`")

    def test_what_does_not_depend_on_the_language_is_compared(self) -> None:
        for old, new, words in (
            ("](/tools/)", "](/download/)", ["lacks the link /tools/", "has the link /download/"]),
            ("{{< web-tool >}}", "", ["lacks the shortcode"]),
            ("nkb packs", "nkb pakete", ["has other blocks of code"]),
            ("## Warum", "Warum", ["has 0 headings, and the English 1"]),
            ("`code`", "`Code`", ["lacks `code`", "has `Code`"]),
            ("webTool: hidden", "webTool: other", ["has another webTool"]),
            ("webTool: hidden\n", "", ["has no webTool"]),
        ):
            with self.subTest(old):
                good = (self.web / "content/de/docs/helper.md").read_text(encoding="utf-8")
                self.change("content/de/docs/helper.md", old, new)
                self.assert_named(*words)
                self.write("content/de/docs/helper.md", good)

    def test_the_front_matter_of_the_home_page_is_compared(self) -> None:
        self.change("content/de/_index.md", "pack/value", "pack/other")
        self.assert_named("has another hero.rows[0].ref")

    def test_a_sentence_left_out_of_the_front_matter_is_named(self) -> None:
        self.change("content/de/_index.md", 'lead = "Worte"\n', "")
        self.assert_named("has no hero.lead")

    def test_a_card_that_leads_elsewhere_is_named(self) -> None:
        self.change("content/de/tools/_index.md", "- /docs/helper", "- /download")
        self.assert_named("has another cards")

    def test_a_word_with_another_place_for_a_number_is_named(self) -> None:
        self.change("i18n/de.toml", 'other = "{{ .n }} Zeichen"', 'other = "{{ .count }} Zeichen"')
        self.assert_named("asks for something the English has not", "does not say everything")

    def test_a_language_without_a_file_of_words_is_named(self) -> None:
        (self.web / "i18n/de.toml").unlink()
        self.assert_named("de: there is no i18n/de.toml")

    def test_a_word_the_site_does_not_have_is_named(self) -> None:
        self.change("i18n/de.toml", "[clear]", "[cleer]")
        self.assert_named("the word cleer is not one the site has")

    def test_a_name_there_is_nothing_to_stamp_under_is_said(self) -> None:
        self.assertEqual(site_translations.stamp(self.web, ["/nowhere"]), ["de: there is no /nowhere to stamp"])


if __name__ == "__main__":
    unittest.main()
