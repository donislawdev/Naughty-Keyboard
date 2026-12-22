"""The side panel drawn in Chrome and in Firefox without a screen, in every state of its gallery.

    python extension/tests/panel_render.py [--browsers chrome,firefox] [--out DIR]

Puts the panel's view and style sheets beside the gallery (extension/gallery/),
with the tokens and the typeface the build gives them, opens the gallery and
saves a picture of every state at every width, for a person to look at:
`target/tmp/extension-render/<browser>/<state>-<width>.png`.

It also measures what the pictures promise, so a look that broke is red without
anyone looking:

- no state is wider than the width the browser gives it, so the panel never
  scrolls sideways;
- every line the panel cut at its end carries the whole of it in a tooltip, and
  so does what a value breaks when its lines run out;
- the typeface values are shown in is the one the extension carries;
- in a window shorter than the panel, the pack and the next value stay at its
  top and what the tool says at its bottom, as the palette never scrolls them
  away;
- the Tools window's list is as tall as all its rows while it draws only the ones
  near the view, and scrolled to its end by a key it draws the last one.

Each measurement is also pointed at what is made to fail it - a frame wider
than its width with a cut line and no tooltip, the bands taken off their edges -
and must find exactly that, or the run is red: a check nobody has seen fail
cannot be told from one that reads nothing.

Exit 0 when every browser passed, 1 when one was red, 2 when one could not be
measured (its browser did not start).
"""

import argparse
import functools
import http.server
import importlib.util
import json
import shutil
import sys
import tempfile
import threading
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from kit import ROOT, NotMeasured, Red  # noqa: E402
from fields import STARTS  # noqa: E402

spec = importlib.util.spec_from_file_location("build", ROOT / "extension" / "build.py")
build = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build)

GALLERY = ROOT / "extension" / "gallery"
PANEL_FILES = ("panel.css", "panel-view.js")
# The parts the view imports.
VIEW_PARTS = "view"

# Every frame of the gallery measured in the page: what overflows and what is
# cut without saying what it cut. One function for the gallery and the frame
# made to fail, so the control tests the very code the gallery is judged by.
MEASURE = """
const frames = arguments[0] ? [...document.querySelectorAll(arguments[0])] : [];
const problems = [];
for (const frame of frames) {
  const where = frame.dataset.state + " @ " + frame.dataset.width;
  if (frame.scrollWidth > frame.clientWidth) {
    problems.push(where + ": " + frame.scrollWidth + " px wide in " + frame.clientWidth);
  }
  for (const cut of frame.querySelectorAll(".cut, .breaks, .sample")) {
    const over = cut.scrollWidth > cut.clientWidth || cut.scrollHeight > cut.clientHeight;
    if (over && cut.title !== cut.textContent) {
      problems.push(where + ": cut without the whole of it in a tooltip: " +
        JSON.stringify(cut.textContent.slice(0, 40)));
    }
  }
}
return JSON.stringify(problems);
"""

# A frame made to fail both measurements, put beside the gallery.
CONTROL = """
const frame = document.createElement("div");
frame.className = "frame w320 control";
frame.dataset.state = "control";
frame.dataset.width = "320";
const wide = document.createElement("div");
wide.textContent = "x".repeat(400);
const cut = document.createElement("div");
cut.className = "cut";
cut.textContent = "y ".repeat(400);
frame.append(wide, cut);
document.getElementById("gallery").append(frame);
"""

# The panel as the whole page in a window shorter than it: at the top of the
# page the status line stands at the window's bottom edge, and at the end of it
# the pack and the next value stand at the top edge.
STUCK = """
const height = window.innerHeight;
const tall = document.documentElement.scrollHeight;
window.scrollTo(0, 0);
const status = document.querySelector(".status").getBoundingClientRect().bottom;
window.scrollTo(0, tall);
const top = document.querySelector(".top").getBoundingClientRect().top;
return JSON.stringify({height, tall, status, top, scrolled: window.scrollY});
"""
# What takes the two bands off their edges, for the control.
UNSTUCK = """
const style = document.createElement("style");
style.textContent = ".top, .status { position: static !important; }";
document.head.append(style);
"""
STUCK_STATE = "report-copied"

# The list of the Tools window: how tall it is, how many rows it drew, and which row
# stands last in view once `End` was pressed in the box.
CHARACTERS = """
const list = document.querySelector(".characters");
const row = list.querySelector(".character").offsetHeight;
const count = Number(list.querySelector(".character").getAttribute("aria-setsize"));
const read = { tall: list.scrollHeight, rows: count * row, count,
  drawn: list.querySelectorAll(".character").length };
document.querySelector(".query.keyboard").dispatchEvent(new KeyboardEvent("keydown", { key: arguments[0] }));
list.dispatchEvent(new Event("scroll"));
const edge = list.getBoundingClientRect().bottom;
const seen = [...list.querySelectorAll(".character")].filter(
  (made) => made.getBoundingClientRect().top < edge - 1);
read.last = Number(seen.at(-1)?.getAttribute("aria-posinset") ?? 0);
return JSON.stringify(read);
"""
CHARACTERS_STATE = "tools-long"

FONT_LOADED = """
const done = arguments[arguments.length - 1];
document.fonts.ready.then(() => done(JSON.stringify([...document.fonts]
  .filter((face) => face.status === "loaded").map((face) => face.family))));
"""


def assemble(work):
    """The panel's files as the build ships them, and the gallery beside them."""
    for name in PANEL_FILES:
        shutil.copy2(build.SOURCE / name, work / name)
    shutil.copytree(build.SOURCE / VIEW_PARTS, work / VIEW_PARTS)
    build.write_text(work / build.TOKENS_CSS, build.tokens_css(build.design_tokens()))
    (work / "fonts").mkdir()
    shutil.copy2(build.FONTS / build.FONT_FILE, work / "fonts" / build.FONT_FILE)
    for path in GALLERY.iterdir():
        shutil.copy2(path, work / path.name)


def serve(folder):
    class Quiet(http.server.SimpleHTTPRequestHandler):
        # A browser runs a module only under a type for scripts, and on Windows
        # the type of a file comes from the registry, where any program may
        # have changed it.
        extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".js": "text/javascript"}

        def log_message(self, *args):
            pass

    server = http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0), functools.partial(Quiet, directory=str(folder)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def measure(driver, selector):
    return json.loads(driver.execute_script(MEASURE, selector))


def stuck_wrong(driver):
    """What keeps the pack, the next value and the status line off their edges, or None."""
    read = json.loads(driver.execute_script(STUCK))
    if read["tall"] <= read["height"]:
        return "the panel is not taller than the window, so nothing was measured: %r" % read
    wrong = []
    if abs(read["status"] - read["height"]) > 1:
        wrong.append("the status line ends at %s in a window %s tall" % (read["status"], read["height"]))
    if abs(read["top"]) > 1 or read["scrolled"] <= 0:
        wrong.append("scrolled %s, the pack stands at %s" % (read["scrolled"], read["top"]))
    return "; ".join(wrong) or None


def stays_in_view(driver, page):
    """The bands the palette never scrolls away stay at their edges of a short panel."""
    driver.set_window_size(500, 560)
    driver.get(page + "?state=" + STUCK_STATE)
    wrong = stuck_wrong(driver)
    if wrong:
        raise Red(wrong)
    driver.execute_script(UNSTUCK)
    if stuck_wrong(driver) is None:
        raise Red("the bands taken off their edges still measured as at them")


def characters_wrong(driver, page, key):
    """What is wrong with the list of a long text after `key`, or None."""
    driver.get(page + "?state=" + CHARACTERS_STATE)
    read = json.loads(driver.execute_script(CHARACTERS, key))
    if read["drawn"] >= read["count"]:
        return "every row was drawn, so nothing was measured: %r" % read
    wrong = []
    if read["tall"] != read["rows"]:
        wrong.append("the list is %(tall)s px tall and its rows %(rows)s" % read)
    if read["last"] != read["count"]:
        wrong.append("the last row in view is %(last)s of %(count)s" % read)
    return "; ".join(wrong) or None


def scrolls_to_the_last_character(driver, page):
    wrong = characters_wrong(driver, page, "End")
    if wrong:
        raise Red(wrong)
    if characters_wrong(driver, page, "F5") is None:
        raise Red("a list nobody scrolled still measured as at its end")


def render(browser, driver, page, out, log):
    from selenium.webdriver.common.by import By

    driver.set_window_size(1300, 2600)
    driver.get(page)
    driver.set_script_timeout(20)
    families = json.loads(driver.execute_async_script(FONT_LOADED))
    if not any("DejaVu Sans Mono" in family for family in families):
        raise Red("the typeface of values did not load: %r" % families)
    problems = measure(driver, ".frame:not(.control)")
    folder = out / browser
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir(parents=True)
    frames = driver.find_elements(By.CSS_SELECTOR, ".frame")
    for frame in frames:
        frame.screenshot(str(folder / ("%s-%s.png" % (frame.get_attribute("data-state"),
                                                       frame.get_attribute("data-width")))))
    log("%d pictures in %s" % (len(frames), folder))
    driver.execute_script(CONTROL)
    control = measure(driver, ".frame.control")
    if len(control) != 2:
        raise Red("the frame made to fail gave %d problems, not 2: %r" % (len(control), control))
    if problems:
        raise Red("\n  ".join(problems))
    stays_in_view(driver, page)
    scrolls_to_the_last_character(driver, page)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--browsers", default="chrome,firefox")
    parser.add_argument("--out", type=Path, default=ROOT / "target" / "tmp" / "extension-render")
    args = parser.parse_args(argv)
    site = Path(tempfile.mkdtemp(prefix="nkb-ext-gallery-"))
    verdict = 0
    try:
        assemble(site)
        server = serve(site)
        page = "http://127.0.0.1:%d/gallery.html" % server.server_address[1]
        try:
            for browser in args.browsers.split(","):
                def log(line, browser=browser):
                    print("%s: %s" % (browser, line), flush=True)
                work = tempfile.mkdtemp(prefix="nkb-ext-render-")
                try:
                    driver = STARTS[browser](work)
                    try:
                        log("%s %s" % (browser, driver.capabilities.get("browserVersion", "?")))
                        render(browser, driver, page, args.out, log)
                    finally:
                        driver.quit()
                    log("PASS")
                except Red as red:
                    log("FAIL:\n  %s" % red)
                    verdict = max(verdict, 1)
                except NotMeasured as why:
                    log("NOT MEASURED: %s" % why)
                    verdict = 2
                finally:
                    shutil.rmtree(work, ignore_errors=True)
        finally:
            server.shutdown()
    finally:
        shutil.rmtree(site, ignore_errors=True)
    return verdict


if __name__ == "__main__":
    sys.exit(main())
