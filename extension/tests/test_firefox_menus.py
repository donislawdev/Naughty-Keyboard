"""The letters firefox_menus.py reads out of Firefox's menu bar texts.

  python -m unittest discover -s extension/tests -p "test_*.py"
"""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import firefox_menus  # noqa: E402

LETTERS = dict(zip(firefox_menus.MENUS, "FEVSBPTH"))
ENGLISH = "".join("%s =\n    .label = A menu\n    .accesskey = %s\n" % pair
                  for pair in LETTERS.items())


class TheLetters(unittest.TestCase):
    def test_english_gives_the_letter_of_each_menu(self):
        self.assertEqual(firefox_menus.access_keys(ENGLISH), LETTERS)

    def test_an_item_inside_a_menu_is_not_a_menu(self):
        text = ENGLISH + "menu-file-new-tab =\n    .label = New Tab\n    .accesskey = X\n"
        self.assertNotIn("X", firefox_menus.access_keys(text).values())

    def test_a_menu_with_no_translation_has_the_english_letter(self):
        keys = {"menu-tools": "N", "menu-file": "p"}
        self.assertEqual(firefox_menus.letters(keys, LETTERS), "BEHNPSV")

    def test_a_letter_of_another_script_is_left_out(self):
        keys = {menu: chr(0x0424) for menu in firefox_menus.MENUS}
        self.assertEqual(firefox_menus.letters(keys, LETTERS), "")

    def table_of(self, texts):
        """The table of a folder that holds each language's text."""
        with tempfile.TemporaryDirectory() as folder:
            for language, text in texts.items():
                path = Path(folder) / language / "browser" / "browser" / "menubar.ftl"
                path.parent.mkdir(parents=True)
                path.write_text(text, encoding="utf-8")
            return firefox_menus.table(Path(folder))

    def test_each_language_folder_is_a_row(self):
        polish = "menu-tools =\n    .accesskey = N\n"
        self.assertEqual(self.table_of({"pl": polish, "en-US": ENGLISH}),
                         [("en-US", "BEFHPSTV"), ("pl", "BEFHNPSV")])

    def test_an_english_text_that_is_not_there_or_lacks_a_menu_is_refused(self):
        polish = "menu-tools =\n    .accesskey = N\n"
        for texts in ({"pl": polish}, {"pl": ENGLISH, "en-US": polish}):
            with self.assertRaisesRegex(SystemExit, "en-US.*menu-file"):
                self.table_of(texts)


if __name__ == "__main__":
    unittest.main()
