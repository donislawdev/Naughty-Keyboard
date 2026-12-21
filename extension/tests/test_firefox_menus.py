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

    def test_an_english_text_without_a_menu_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "menu-tools"):
            firefox_menus.table(Path("."), {k: v for k, v in LETTERS.items() if k != "menu-tools"})

    def test_each_language_folder_is_a_row(self):
        with tempfile.TemporaryDirectory() as folder:
            text = Path(folder) / "pl" / "browser" / "browser" / "menubar.ftl"
            text.parent.mkdir(parents=True)
            text.write_text("menu-tools =\n    .accesskey = N\n", encoding="utf-8")
            self.assertEqual(firefox_menus.table(Path(folder), LETTERS),
                             [("en-US", "BEFHPSTV"), ("pl", "BEFHNPSV")])


if __name__ == "__main__":
    unittest.main()
