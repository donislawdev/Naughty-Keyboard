"""The manifests extension/build.py writes, and the check it runs on what it built.

    python -m unittest discover -s extension/tests -p "test_*.py"

No browser and no Rust toolchain: the folder under check is assembled from the
real sources, the real facts and a stand-in for the module. Every rule of the
check is also pointed at a folder that breaks it, because a check nobody has
seen fail cannot be told from one that reads nothing.
"""

import importlib.util
import json
import re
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


def wasm_holding(text):
    """A module that imports what the bridge does and carries `text` in a custom section."""
    body = name("x") + text.encode("utf-8")
    return wasm_importing(BRIDGE_IMPORT) + b"\x00" + leb(len(body)) + body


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

    def on(self, keys, system):
        """The chord a browser takes from `keys` on `system`, None when none."""
        return keys.get(system, keys.get("default"))

    def test_firefox_is_asked_for_no_letter_that_opens_a_menu_in_english(self):
        suggested = self.suggested("firefox")
        self.assertEqual(len(suggested), 14)
        for action in ACTIONS:
            for system in ("windows", "linux"):
                chord = self.on(suggested[action["id"]], system)
                with self.subTest(action=action["id"], system=system):
                    if action["id"] == "toggle-visibility":
                        self.assertIsNone(chord)
                    else:
                        self.assertTrue(chord.startswith("Alt+Shift+"), chord)
                        self.assertNotIn(chord.removeprefix("Alt+Shift+"), set("FEVSBPTH"))
        self.assertEqual(self.on(suggested["previous-value"], "linux"), "Alt+Shift+Comma")
        self.assertEqual(self.on(suggested["copy-report"], "windows"), "Alt+Shift+9")

    def test_firefox_on_a_mac_takes_the_programs_command_option_chords(self):
        suggested = self.suggested("firefox")
        for action in ACTIONS:
            mac = self.on(suggested[action["id"]], "mac")
            if action["id"] in build.FIREFOX_MAC_KEYS:
                continue
            self.assertEqual(mac, "Command+Alt+" + action["mac_key"], action["id"])
        # Space is the system's on a Mac, the program uses F there, and Firefox
        # keeps Command+Option+F for itself.
        self.assertEqual(self.on(suggested["open-packs"], "mac"), "Command+Alt+L")

    def test_previous_pack_is_the_testers_to_choose_in_firefox_on_a_mac(self):
        # Its default would reach the Mac as Option+Shift+Z, which types a character.
        keys = self.suggested("firefox")["previous-pack"]
        self.assertIsNone(self.on(keys, "mac"))
        self.assertEqual(keys, {"windows": "Alt+Shift+Z", "linux": "Alt+Shift+Z"})

    def test_find_a_value_has_a_letter_of_its_own_on_windows(self):
        self.assertEqual(self.suggested("firefox")["open-packs"],
                         {"default": "Alt+Shift+Space", "windows": "Alt+Shift+L",
                          "mac": "Command+Alt+L"})
        for browser in build.BROWSERS:
            differ = [name for name, keys in self.suggested(browser).items()
                      if self.on(keys, "windows") != self.on(keys, "linux")]
            self.assertEqual(differ, ["open-packs"] if browser == "firefox" else [])
        others = {self.on(keys, "windows") for name, keys in self.suggested("firefox").items()
                  if name != "open-packs"}
        self.assertNotIn("Alt+Shift+L", others)

    def test_chrome_on_a_mac_keeps_control_shift(self):
        for keys in self.suggested("chrome").values():
            self.assertTrue(keys["mac"].startswith("MacCtrl+Shift+"), keys)

    def test_every_action_has_a_name(self):
        named = build.messages(ACTIONS)
        for action in ACTIONS:
            if action["id"] not in build.OWN_NAMES:
                self.assertEqual(named[build.message_name(action["id"])]["message"], action["name"])
        self.assertEqual(named["command_toggle_visibility"]["message"], "Show or hide the panel")

    def test_an_own_name_the_messages_do_not_give_stops_the_build(self):
        with mock.patch.object(build, "OWN_NAMES", ("toggle-visibility", "next-pack")):
            with self.assertRaises(build.BuildError):
                build.messages(ACTIONS)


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

    def test_a_tab_that_is_not_registered_is_refused(self):
        for script, line in (("panel.js", "ext.tabs.create({ url: page });"),
                             ("background.js", "ext.tabs.create({ url: page });")):
            folder = self.folder()
            folder.append(script, "\n%s\n" % line)
            self.assertEqual(len(folder.problems()), 1, (script, folder.problems()))

    def test_each_place_of_the_module_fetches_only_its_file(self):
        for script in ("content.js", "background.js", "panel.js"):
            folder = self.folder()
            text = (folder.path / script).read_text(encoding="utf-8")
            self.assertIn('const MODULE_FILE = "%s";' % build.MODULE, text, script)
            (folder.path / script).write_text(
                text.replace('const MODULE_FILE = "%s";' % build.MODULE,
                             'const MODULE_FILE = "other.wasm";'), encoding="utf-8")
            self.assertEqual(len(folder.problems()), 1, (script, folder.problems()))

    def test_only_the_background_loads_a_script_and_only_the_bridge(self):
        for script, line in (("background.js", "importScripts('panel.js');"),
                             ("panel.js", 'importScripts("nkb_web.js");'),
                             ("background.js", "const load = importScripts;")):
            folder = self.folder()
            folder.append(script, "\n%s\n" % line)
            self.assertTrue(folder.problems(), (script, line))

    def test_a_script_imports_only_files_of_the_extension(self):
        for line in ('import { x } from "https:/cdn.example/x.js";', 'import { x } from "//cdn.example/x.js";',
                     'import { x } from "/panel.js";', 'import { x } from "./view/gone.js";',
                     'import { x } from "../outside.js";', 'import "./view/parts.js";',
                     "import { x } from './view/parts.js';", 'export { line } from "./view/parts.js";',
                     'export * from "./view/parts.js";', 'const parts = import("./view/parts.js");'):
            folder = self.folder()
            (folder.work / "outside.js").write_text("export const x = 1;\n", encoding="utf-8")
            folder.append("panel-view.js", "\n%s\n" % line)
            self.assertEqual(len(folder.problems()), 1, (line, folder.problems()))
        folder = self.folder()
        folder.append(build.BRIDGE, '\nimport("./panel.js");\n')
        self.assertEqual(len(folder.problems()), 1, folder.problems())
        folder = self.folder()
        folder.append("panel-view.js", '\nimport {\n  line,\n  pill,\n} from "./view/parts.js";\n'
                                       '// import("./elsewhere.js") in a comment loads nothing\n')
        self.assertEqual(folder.problems(), [])

    def test_a_page_script_never_names_navigator(self):
        for reach in ("navigator.clipboard.writeText('x');", "const seen = navigator;"):
            for script in build.PAGE_SCRIPTS:
                folder = self.folder()
                folder.append(script, "\n%s\n" % reach)
                self.assertIn("%s reaches navigator" % script, folder.problems(), (script, reach))

    def test_no_script_reads_the_clipboard_but_a_paste_into_the_tools_window(self):
        for reach in ("navigator.clipboard.readText();", "navigator.clipboard.read();",
                      "navigator.clipboard?.read();", 'document.execCommand("paste");',
                      "const held = event.clipboardData;"):
            for script in ("panel.js", "background.js"):
                folder = self.folder()
                folder.append(script, "\n%s\n" % reach)
                self.assertEqual(len(folder.problems()), 1, (script, reach, folder.problems()))

    def test_the_page_with_no_window_is_chromes_alone(self):
        self.assertTrue((self.folder("chrome").path / "offscreen.html").exists())
        firefox = self.folder("firefox").path
        self.assertEqual([path.name for path in firefox.glob("offscreen.*")], [])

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


class TheMachine(unittest.TestCase):
    """The module names no path of the machine that built it, so the review at
    addons.mozilla.org can build the same bytes, and the shipped file carries
    nobody's home folder."""

    PANIC_AT = "called `Option::unwrap()` on a `None` value%sregistry/src/index.crates.io-1949cf8c6b5b557f/hashbrown-0.17.1/src/raw.rs"

    def problems(self, text):
        folder = Folder("chrome", module=wasm_holding(text))
        self.addCleanup(folder.close)
        return [p for p in folder.problems() if p.startswith("the module")]

    def test_a_crate_named_from_the_remapped_folder_passes(self):
        self.assertEqual(self.problems(self.PANIC_AT % (build.CARGO_HOME_IN_MODULE + "/")), [])

    def test_a_crate_named_from_a_home_folder_is_refused(self):
        for home in ("/home/someone/.cargo/", "C:\\Users\\someone\\.cargo\\", "/Users/someone/.cargo/",
                     "/usr/local/cargo/"):
            self.assertEqual(len(self.problems(self.PANIC_AT % home)), 1, home)

    def test_the_folder_it_was_built_in_is_refused(self):
        self.assertEqual(len(self.problems("src at %s/crates/nkb-web" % build.ROOT.as_posix())), 1)

    def test_the_compiler_is_told_where_the_crates_stand_and_nothing_else(self):
        with mock.patch.dict(build.os.environ, {"CARGO_HOME": "/opt/cargo", "RUSTFLAGS": "-C target-cpu=native"}):
            env = build.module_environment()
        self.assertNotIn("RUSTFLAGS", env)
        flags = env["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
        self.assertIn("--remap-path-prefix=%s=<cargo>" % Path("/opt/cargo"), flags)
        self.assertTrue(all(flag.startswith("--remap-path-prefix=") for flag in flags), flags)


def png(size):
    """The header of a PNG drawn at `size` px: all the build reads of one."""
    return build.PNG_SIGNATURE + ihdr_chunk(size)


def ihdr_chunk(size):
    return (13).to_bytes(4, "big") + b"IHDR" + size.to_bytes(4, "big") + size.to_bytes(4, "big") + bytes(5)


def icns(*entries):
    body = b"".join(kind + (len(data) + 8).to_bytes(4, "big") + data for kind, data in entries)
    return b"icns" + (len(body) + 8).to_bytes(4, "big") + body


class TheRelease(unittest.TestCase):
    """The release describes the extension from .github/release/archives.toml:
    the browsers it packs, and the files of the repository the bill of
    materials lists for them. Both are what this build does."""

    def test_the_release_table_names_what_the_build_writes_and_carries(self):
        import tomllib
        with open(build.ROOT / ".github" / "release" / "archives.toml", "rb") as handle:
            table = tomllib.load(handle)["extension"]
        self.assertEqual(tuple(table["browsers"]), build.BROWSERS)
        carried = [path.relative_to(build.ROOT).as_posix() for path in (build.FONTS / build.FONT_FILE,
                                                                       build.ICON_SOURCE)]
        self.assertEqual(sorted(table["carries"]), sorted(carried))


class TheSiteFacts(unittest.TestCase):
    """What the website says about the extension is what this build writes, and
    the README names the same oldest browsers."""

    def test_the_file_is_what_the_build_writes(self):
        written = json.loads(build.SITE_FACTS.read_text(encoding="utf-8"))
        self.assertEqual(written, build.site_facts(),
                         "web/data/facts/extension.json is not what the build writes: "
                         "run python extension/build.py --site-facts")

    def test_the_keys_of_each_system_are_the_ones_its_browser_reads(self):
        keys = {"default": "Alt+Shift+N", "mac": "Command+Alt+N"}
        self.assertEqual(build.chord_on(keys, "windows"), "Alt+Shift+N")
        self.assertEqual(build.chord_on(keys, "mac"), "Option+Command+N")
        self.assertEqual(build.chord_on({"default": "Alt+Shift+N", "mac": "MacCtrl+Shift+N"}, "mac"),
                         "Control+Shift+N")
        self.assertEqual(build.chord_on({"default": "Alt+Shift+N", "windows": "Alt+Shift+L"}, "windows"),
                         "Alt+Shift+L")
        self.assertEqual(build.chord_on({"default": "Alt+Shift+N", "windows": "Alt+Shift+L"}, "linux"),
                         "Alt+Shift+N")
        self.assertIsNone(build.chord_on({"windows": "Alt+Shift+A", "linux": "Alt+Shift+A"}, "mac"))
        self.assertIsNone(build.chord_on({}, "linux"))

    def test_the_site_says_what_stands_in_for_a_letter_a_menu_takes(self):
        facts = {action["id"]: action["firefox"] for action in build.site_facts()["actions"]}
        self.assertEqual(facts["next-value"]["windows"]["instead"], "Alt+Shift+Period")
        self.assertEqual(facts["open-packs"]["windows"]["instead"], "Alt+Shift+J")
        # Space is no letter, and no menu of Firefox opens on a Mac.
        self.assertNotIn("instead", facts["open-packs"]["linux"])
        self.assertNotIn("instead", facts["next-value"]["mac"])
        self.assertNotIn("instead", facts["restart-pack"]["windows"])

    def test_chrome_leaves_its_own_chords_to_the_tester(self):
        facts = {action["id"]: action for action in build.site_facts()["actions"]}
        for action in build.CHROME_SUGGESTED:
            with self.subTest(action=action):
                on = facts[action]["chrome"]
                self.assertEqual([on[system]["assigned"] for system in build.SYSTEMS],
                                 [system in build.CHROME_ASSIGNS_ON for system in build.SYSTEMS])
                self.assertTrue(all(on[system]["keys"] for system in build.SYSTEMS))
        unsuggested = [a for a in facts if a not in build.CHROME_SUGGESTED]
        self.assertTrue(unsuggested)
        for action in unsuggested:
            self.assertFalse(any(facts[action]["chrome"][s]["keys"] for s in build.SYSTEMS), action)

    def test_the_readme_names_the_same_oldest_browsers(self):
        readme = (build.ROOT / "README.md").read_text(encoding="utf-8")
        oldest = build.site_facts()["oldest"]
        for name, words in (("chrome", "Chrome %d or newer"), ("firefox", "Firefox %d or newer")):
            with self.subTest(browser=name):
                self.assertIn(words % oldest[name], readme)


class TheIcons(unittest.TestCase):
    """The icons come out of the programs' .icns, at the sizes the manifest
    names, and the check refuses a manifest whose icon is not the file it
    claims to be."""

    def folder(self, browser="chrome"):
        folder = Folder(browser)
        self.addCleanup(folder.close)
        return folder

    def test_the_real_icns_gives_every_size(self):
        icons = build.icons_of(build.ICON_SOURCE.read_bytes())
        self.assertEqual({size: build.png_size(data) for size, data in icons.items()},
                         {size: (size, size) for size in build.ICON_SIZES})

    def test_the_first_entry_of_a_size_is_taken_and_a_missing_size_is_refused(self):
        found = build.icons_of(icns((b"icp4", png(16) + b"first"), (b"ic11", png(16) + b"second"),
                                    (b"ic07", png(128))), sizes=(16, 128))
        self.assertTrue(found[16].endswith(b"first"))
        with self.assertRaises(build.BuildError):
            build.icons_of(icns((b"icp4", png(16))), sizes=(16, 32))

    def test_an_entry_longer_than_the_file_is_refused(self):
        entry = b"icp4" + (len(png(16)) + 8 + 100).to_bytes(4, "big") + png(16)
        with self.assertRaises(build.BuildError):
            build.icons_of(b"icns" + (len(entry) + 8).to_bytes(4, "big") + entry, sizes=(16,))

    def test_a_clean_folder_names_its_icons_in_both_browsers(self):
        for browser in build.BROWSERS:
            folder = self.folder(browser)
            manifest = json.loads((folder.path / "manifest.json").read_text(encoding="utf-8"))
            self.assertEqual(sorted(manifest["icons"], key=int), [str(s) for s in build.ICON_SIZES])
            self.assertEqual(build.icon_problems(manifest, folder.path), [])

    def test_an_icon_that_is_missing_or_another_size_is_refused(self):
        folder = self.folder()
        (folder.path / build.icon_path(32)).unlink()
        self.assertEqual(len(folder.problems()), 2)   # the action's 32 px icon, and the manifest's
        folder = self.folder("firefox")
        (folder.path / build.icon_path(128)).write_bytes(png(64))
        self.assertEqual(len(folder.problems()), 1)
        folder = self.folder()
        folder.edit_manifest(lambda m: m.pop("icons"))
        self.assertEqual(folder.problems(), ["manifest.json names no %d px icon" % max(build.ICON_SIZES)])


class TheLook(unittest.TestCase):
    """The panel draws with the program's tokens, and only with them."""

    def folder(self, browser="chrome"):
        folder = Folder(browser)
        self.addCleanup(folder.close)
        return folder

    def test_the_tokens_are_the_programs(self):
        folder = self.folder()
        css = (folder.path / build.TOKENS_CSS).read_text(encoding="utf-8")
        slint = build.TOKENS.read_text(encoding="utf-8")
        for token, kind in (("surface", "color"), ("space-4", "length"), ("type-preview", "length"),
                            ("alpha-disabled", "float"), ("breaks-lines", "int")):
            value = re.search(r"out property <%s> %s: (.+?);" % (kind, token), slint).group(1)
            self.assertIn("--%s: %s;" % (token, value), css)
        self.assertIn('font-family: "DejaVu Sans Mono";', css)
        self.assertTrue((folder.path / "fonts" / build.FONT_FILE).exists())

    def test_the_heart_is_the_palettes_outline_at_the_tokens_size(self):
        tokens = build.design_tokens()
        shape = build.heart_shape(tokens)
        # heart.slint starts at (12, 21.35) in a box from (2, 3) of 20 by
        # 18.35: the bottom point, halfway across, at the full height.
        width = float(tokens["heart-width"][:-2])
        height = float(tokens["heart-height"][:-2])
        self.assertTrue(shape.startswith('path("M %g %g L ' % (width / 2, height)), shape)
        self.assertTrue(shape.endswith(' Z")'), shape)
        numbers = [float(n) for n in re.findall(r"-?\d+(?:\.\d+)?", shape)]
        xs, ys = numbers[0::2], numbers[1::2]
        self.assertEqual((min(xs), max(xs)), (0, width))
        self.assertEqual((min(ys), max(ys)), (0, height))
        css = (self.folder().path / build.TOKENS_CSS).read_text(encoding="utf-8")
        self.assertIn("--heart-shape: %s;" % shape, css)

    def test_a_heart_drawn_otherwise_stops_the_build(self):
        work = Path(tempfile.mkdtemp(prefix="nkb-ext-heart-"))
        self.addCleanup(shutil.rmtree, work, True)
        def path(*steps):
            return "Path {\n%s\n}" % "\n".join(steps)

        viewbox = ["viewbox-x: 0;", "viewbox-y: 0;", "viewbox-width: 2;", "viewbox-height: 2;"]
        no_viewbox = path("MoveTo {", "x: 1;", "y: 2;", "}", "Close { }")
        no_y = path(*viewbox, "MoveTo {", "x: 1;", "}", "Close { }")
        for drawing in (no_viewbox, no_y):
            heart = work / "heart.slint"
            heart.write_text(drawing, encoding="utf-8")
            with mock.patch.object(build, "HEART", heart), self.assertRaises(build.BuildError):
                build.heart_shape(build.design_tokens())

    def test_the_panel_names_tokens_there_are(self):
        # The clean folder passing says the real style sheet names only tokens
        # there are - that is what the next test makes fail.
        self.assertEqual(style_problems(self.folder()), [])

    def test_a_raw_value_in_a_style_sheet_is_refused(self):
        for raw in ("color: #fff;", "margin: 3px;", "width: 50%;", "background: rgb(1, 2, 3);",
                    "gap: .5em;", "color: oklch(0.7 0.1 200);"):
            folder = self.folder()
            folder.append("panel.css", "\n.x { %s }\n" % raw)
            self.assertEqual(len(style_problems(folder)), 1, (raw, style_problems(folder)))

    def test_a_raw_value_in_a_comment_or_a_bare_number_is_not(self):
        folder = self.folder()
        folder.append("panel.css", "\n/* 12px, #fff */\n.x { flex: 1 }\n.y { z-index: 2 }\n.z { top: 0 }\n")
        self.assertEqual(style_problems(folder), [])

    def test_a_token_that_is_not_there_is_refused(self):
        folder = self.folder()
        folder.append("panel.css", "\n.x { color: var(--surface-glow); }\n")
        self.assertEqual(len(style_problems(folder)), 1)

    def test_a_style_sheet_that_loads_from_elsewhere_is_refused(self):
        for source in ("https://fonts.example/x.woff2", "/x.woff2", "data:font/woff2;base64,AA"):
            folder = self.folder()
            folder.append("panel.css", '\n@font-face { src: url("%s"); }\n' % source)
            self.assertEqual(len(style_problems(folder)), 1, source)

    def test_a_style_set_on_an_element_is_refused(self):
        for file, code in (("panel-view.js", "made.style.color = 'red';"),
                           ("panel.js", "root.setAttribute('style', 'color: red');"),
                           ("panel.html", '<p style="color: red"></p>')):
            folder = self.folder()
            folder.append(file, "\n%s\n" % code)
            self.assertEqual(len(style_problems(folder)), 1, (file, style_problems(folder)))

    def test_a_typeface_without_its_licence_is_refused(self):
        folder = self.folder()
        (folder.path / "fonts" / build.FONT_LICENCE).unlink()
        self.assertEqual(len(style_problems(folder)), 1)

    def test_a_token_a_style_sheet_cannot_take_stops_the_build(self):
        work = Path(tempfile.mkdtemp(prefix="nkb-ext-tokens-"))
        self.addCleanup(shutil.rmtree, work, True)
        for line in ("out property <length> gap: Tokens.space-1 * 2;",
                     "out property <color> ground: red;",
                     "out property <brush> wash: #000000;"):
            tokens = work / "tokens.slint"
            tokens.write_text('out property <string> font-mono: "X";\n%s\n' % line, encoding="utf-8")
            with mock.patch.object(build, "TOKENS", tokens), self.assertRaises(build.BuildError):
                build.design_tokens()


class TheWords(unittest.TestCase):
    """A person reads the extension's words through translation keys only (`D209` pkt 17)."""

    def folder(self, browser="chrome"):
        folder = Folder(browser)
        self.addCleanup(folder.close)
        return folder

    def test_the_real_scripts_and_pages_hold_no_words_for_people(self):
        for browser in build.BROWSERS:
            self.assertEqual(words_problems(self.folder(browser)), [], browser)

    def test_words_written_into_a_script_are_refused(self):
        for code in ('made.title = "Copy the value";', "made.title = 'Copied';",
                     "made.textContent = `Sent ${count} values`;", 'line("name", "Not set");'):
            folder = self.folder()
            folder.append("panel-view.js", "\n%s\n" % code)
            self.assertEqual(len(words_problems(folder)), 1, (code, words_problems(folder)))

    def test_text_written_into_a_page_is_refused(self):
        folder = self.folder()
        folder.append("panel.html", "\n<p>Loading the panel</p>\n")
        self.assertEqual(len(words_problems(folder)), 1, words_problems(folder))

    def test_classes_names_and_comments_are_not_words(self):
        folder = self.folder()
        folder.append("panel-view.js", '\n// Copy the value, as the program does.\n'
                      'element("div", "small muted grow");\nelement("div", "find-list some-hook");\n'
                      'root.querySelector("button, .pick");\nconst id = `${name}-${place}`;\n'
                      'ext.i18n.getMessage("panelNotSet");\n')
        self.assertEqual(words_problems(folder), [])

    def test_the_bridge_the_tools_write_is_not_read(self):
        folder = self.folder()
        folder.append(build.BRIDGE, '\nthrow new Error("Unexpected end of the module");\n')
        self.assertEqual(words_problems(folder), [])

    def test_a_listed_word_no_script_holds_is_refused(self):
        folder = self.folder()
        with mock.patch.dict(build.NOT_FOR_PEOPLE, {"Enter": "a key the panel does not compare"}):
            self.assertEqual(len(words_problems(folder)), 1, words_problems(folder))


def style_problems(folder):
    return build.style_problems(folder.path)


def words_problems(folder):
    return build.words_problems(folder.path)


if __name__ == "__main__":
    unittest.main()
