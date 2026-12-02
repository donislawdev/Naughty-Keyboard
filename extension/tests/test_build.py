"""The manifests extension/build.py writes, and the check it runs on what it built.

    python -m unittest discover -s extension/tests -p "test_*.py"

No browser and no Rust toolchain: the folder under check is assembled from the
real sources, the real facts and a stand-in for the module. Every rule of the
check is also pointed at a folder that breaks it, because a check nobody has
seen fail cannot be told from one that reads nothing.
"""

import importlib.util
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("build", HERE.parent / "build.py")
build = importlib.util.module_from_spec(spec)
sys.modules["build"] = build
spec.loader.exec_module(build)

ACTIONS = json.loads(build.FACTS.read_text(encoding="utf-8"))["actions"]


def leb(value):
    out = bytearray()
    while True:
        byte = value & 0x7F
        value >>= 7
        if value:
            out.append(byte | 0x80)
        else:
            out.append(byte)
            return bytes(out)


def name(text):
    raw = text.encode("utf-8")
    return leb(len(raw)) + raw


def wasm_importing(*imports):
    """A WebAssembly module whose only section imports these functions."""
    body = leb(len(imports))
    for where, what in imports:
        body += name(where) + name(what) + b"\x00" + leb(0)
    return b"\0asm\x01\0\0\0" + b"\x02" + leb(len(body)) + body


BRIDGE_IMPORT = ("./nkb_web_bg.js", "__wbindgen_init_externref_table")


class Folder:
    """A built folder of one browser, with a stand-in module and bridge."""

    def __init__(self, browser, module=None):
        self.work = Path(tempfile.mkdtemp(prefix="nkb-ext-test-"))
        bridge = self.work / "bridge"
        bridge.mkdir()
        (bridge / build.BRIDGE).write_text(
            "let wasm_bindgen = (function () {\n  return fetch(module_or_path);\n})();\n",
            encoding="utf-8")
        (bridge / build.MODULE).write_bytes(module or wasm_importing(BRIDGE_IMPORT))
        self.browser = browser
        self.path = self.work / browser
        build.assemble(browser, bridge, self.path)

    def problems(self):
        return build.verify(self.browser, self.path)

    def append(self, file, text):
        with open(self.path / file, "a", encoding="utf-8") as f:
            f.write(text)

    def edit_manifest(self, change):
        manifest = json.loads((self.path / "manifest.json").read_text(encoding="utf-8"))
        change(manifest)
        build.write_json(self.path / "manifest.json", manifest)

    def close(self):
        shutil.rmtree(self.work, ignore_errors=True)


class TheShortcuts(unittest.TestCase):
    def suggested(self, browser):
        return {name: c["suggested_key"]
                for name, c in build.commands(browser, ACTIONS).items() if "suggested_key" in c}

    def test_every_action_is_a_command_in_both_browsers(self):
        for browser in build.BROWSERS:
            self.assertEqual(list(build.commands(browser, ACTIONS)), [a["id"] for a in ACTIONS])
        self.assertEqual(len(ACTIONS), 14)

    def test_chrome_gets_four_suggestions_and_never_five(self):
        suggested = self.suggested("chrome")
        self.assertEqual(sorted(suggested), sorted(build.CHROME_SUGGESTED))
        self.assertLessEqual(len(suggested), build.CHROME_LIMIT)
        self.assertEqual(suggested["next-value"], {"default": "Alt+Shift+N", "mac": "MacCtrl+Shift+N"})

    def test_firefox_leaves_its_menu_keys_to_the_tester(self):
        suggested = self.suggested("firefox")
        self.assertEqual(len(suggested), 14)
        for action in ACTIONS:
            keys = suggested[action["id"]]
            self.assertEqual(keys["mac"], "MacCtrl+Shift+" + action["mac_key"])
            if action["key"] in {"B", "H", "S"}:
                self.assertNotIn("default", keys, action["id"])
            else:
                self.assertEqual(keys["default"], "Alt+Shift+" + action["key"])

    def test_the_mac_family_keeps_the_programs_mac_key(self):
        # Space is the system's on a Mac, and the program uses F there.
        self.assertEqual(self.suggested("firefox")["open-packs"]["mac"], "MacCtrl+Shift+F")

    def test_every_action_has_a_name(self):
        named = build.messages(ACTIONS)
        for action in ACTIONS:
            self.assertEqual(named[build.message_name(action["id"])]["message"], action["name"])


class TheVersion(unittest.TestCase):
    def test_the_version_is_the_programs(self):
        version, full = build.program_version()
        self.assertRegex(version, r"^\d+(\.\d+){0,3}$")
        self.assertTrue(full.startswith(version))


class TheCheck(unittest.TestCase):
    def folder(self, browser="chrome", module=None):
        folder = Folder(browser, module)
        self.addCleanup(folder.close)
        return folder

    def test_a_clean_folder_passes_in_both_browsers(self):
        for browser in build.BROWSERS:
            self.assertEqual(self.folder(browser).problems(), [])

    def test_a_script_that_names_a_way_out_is_refused(self):
        for way in ("new WebSocket(", "XMLHttpRequest", "navigator.sendBeacon(", "new EventSource(",
                    "importScripts(", "'https://example.com'"):
            folder = self.folder()
            folder.append("panel.js", "\n%s\n" % way)
            self.assertTrue(folder.problems(), way)

    def test_a_fetch_that_is_not_registered_is_refused(self):
        folder = self.folder()
        folder.append("background.js", "\nfetch(ext.runtime.getURL('x'));\n")
        self.assertTrue(folder.problems())
        folder = self.folder()
        folder.append("content.js", "\nfetch(ext.runtime.getURL(MODULE_FILE));\n")
        self.assertTrue(folder.problems())

    def test_a_page_that_loads_from_elsewhere_is_refused(self):
        folder = self.folder()
        text = (folder.path / "panel.html").read_text(encoding="utf-8")
        (folder.path / "panel.html").write_text(
            text.replace('src="panel.js"', 'src="//cdn.example/x.js"'), encoding="utf-8")
        self.assertTrue(folder.problems())

    def test_a_manifest_that_asks_for_more_is_refused(self):
        changes = (
            lambda m: m.setdefault("host_permissions", ["<all_urls>"]),
            lambda m: m["permissions"].append("tabs"),
            lambda m: m.setdefault("content_scripts", []),
            lambda m: m["content_security_policy"].update(extension_pages="script-src 'self'"),
            lambda m: m["web_accessible_resources"][0]["resources"].append("content.js"),
            lambda m: m["commands"]["mark-ok"].update(suggested_key={"default": "Alt+Shift+1"}),
            # On a command that is suggested already, so only the chord can be the reason.
            lambda m: m["commands"]["next-value"]["suggested_key"].update(linux="Ctrl+Alt+N"),
        )
        for change in changes:
            folder = self.folder()
            folder.edit_manifest(change)
            self.assertEqual(len(folder.problems()), 1, folder.problems())

    def test_a_page_script_that_reaches_past_its_list_is_refused(self):
        for reach in ("document.cookie;", "element.textContent;", "document.querySelectorAll('input');",
                      "element[name];", "globalThis?.['x'];", "const { cookie } = document;",
                      "eval('x');", "String(location);", "`${element}`;", "String(navigator);"):
            for script in build.PAGE_SCRIPTS:
                folder = self.folder()
                folder.append(script, "\n%s\n" % reach)
                self.assertEqual(len(folder.problems()), 1, (script, reach, folder.problems()))

    def test_comments_and_strings_reach_nothing(self):
        folder = self.folder()
        folder.append("field.js", "\n// document.cookie, location\n/* element[name] */\n"
                                  "const words = ['location', \"cookie\", `top`];\n")
        self.assertEqual(folder.problems(), [])

    def test_a_listed_name_no_script_reaches_is_refused(self):
        with mock.patch.object(build, "PAGE_MEMBERS", build.PAGE_MEMBERS | {"cookie"}):
            self.assertEqual(len(self.folder().problems()), 1)

    def test_a_module_that_imports_from_the_system_is_refused(self):
        folder = self.folder(module=wasm_importing(BRIDGE_IMPORT, ("wasi_snapshot_preview1", "fd_write")))
        self.assertTrue(folder.problems())
        folder = self.folder(module=wasm_importing(("./nkb_web_bg.js", "fetch")))
        self.assertTrue(folder.problems())


if __name__ == "__main__":
    unittest.main()
