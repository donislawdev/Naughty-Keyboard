"""What the tests in a browser share, checked without a browser."""

import contextlib
import importlib.util
import io
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import kit  # noqa: E402  the path above is what finds it

# Every script that takes something from kit.py. The website's own lies outside this folder, so
# a name taken away here breaks it where nobody looks.
SCRIPTS = ("extension/tests/browser.py", "extension/tests/fields.py", "extension/tests/forms.py",
           "extension/tests/panel_render.py", "extension/tests/whole_form.py", "web/tests/tools.py")

ENDS = {"passes": None, "red": kit.Red("a field lost its value"), "silent": kit.NotMeasured("it did not start")}


def run(browser, log):
    log("started")
    if ENDS[browser]:
        raise ENDS[browser]


class EveryBrowser(unittest.TestCase):
    def test_a_red_browser_counts_whatever_the_others_did(self):
        for browsers, wanted in (("passes", 0), ("passes,passes", 0), ("red", 1), ("silent", 2),
                                 ("red,passes", 1), ("passes,red", 1),
                                 ("silent,passes", 2), ("passes,silent", 2),
                                 ("red,silent", 1), ("silent,red", 1)):
            with self.subTest(browsers), contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertEqual(kit.in_every_browser(browsers, run), wanted)
                # A browser that ended badly does not keep the next one from its run.
                self.assertEqual(said.getvalue().count("started"), len(browsers.split(",")))

    def test_each_line_names_its_browser_and_how_it_ended(self):
        with contextlib.redirect_stdout(io.StringIO()) as said:
            kit.in_every_browser("passes,red,silent", run)
        self.assertEqual(said.getvalue().splitlines(), [
            "passes: started", "passes: PASS",
            "red: started", "red: FAIL:", "  a field lost its value",
            "silent: started", "silent: NOT MEASURED: it did not start"])


class Scripts(unittest.TestCase):
    def test_every_script_finds_the_names_it_takes(self):
        for script in SCRIPTS:
            with self.subTest(script):
                name = "loaded_" + Path(script).stem
                spec = importlib.util.spec_from_file_location(name, kit.ROOT / script)
                spec.loader.exec_module(importlib.util.module_from_spec(spec))


if __name__ == "__main__":
    unittest.main()
