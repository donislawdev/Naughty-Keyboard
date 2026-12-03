"""The extension in Chrome and in Firefox, pressed the way a tester presses it.

    python extension/tests/browser.py [--browsers chrome,firefox] [--extension DIR]

Loads the folders `extension/build.py` wrote, opens a page with a field, puts the
caret in the field and presses `Alt+Shift+N` on a real keyboard as far as the
browser can tell: an X server without a screen (Xvfb) with a window manager
(openbox), and the keys sent by `xdotool` through the X server's test
extension. A browser's own shortcuts, an extension's among them, live in the
browser's window and not in the page, so nothing short of a window and a key
press reaches them, and that press is also what gives the extension the page
(the `activeTab` permission).

What it requires:

- the extension loads in each browser, with no error and no warning in Chrome,
- the side panel lists all fourteen actions (in Chrome: geckodriver opens no page
  of an extension, so Firefox's panel waits for the tests of the panel itself),
- the press types the first value of the first built-in pack into the field,
  exactly - the value read from the pack file by Python, not by the extension,
- and each press after it, with the focus elsewhere on the same page, the next
  value of the pack: cut at the limit of a field that declares one, into a
  frame of the page's origin and behind a closed shadow root, and into a date
  field with the events the page hears - while a read-only field is left alone
  and the pack stays where it was. The many cases of
  the field adapter run in fields.py, without the extension: here the content
  script runs in the extension's own world, which is what these few cases are
  for.

Two controls run first, and without them the run means nothing (exit code 2):

- A: `xdotool type` into a field gives exactly what was typed, so key presses
  reach the browser at all.
- B: the field is still empty before the press, so the value comes from the
  press and from nothing else.

Chrome does not assign a suggested `Alt+Shift+N` on Linux, where it is Chrome's
own shortcut. The test sets it the way a tester sets it on the browser's
shortcut page, through the same function of that page, and says what Chrome had
assigned before.

Needs Xvfb, openbox and xdotool on the path, and `pip install -r
extension/tests/requirements.txt`. The browsers and their drivers come from
Selenium Manager: Chrome for Testing, because the branded Chrome no longer loads
an extension from the command line, and Firefox. Linux only.
"""

import argparse
import http.server
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent

FIELD_ID = "field"
CONTROL_ID = "control"
TYPED = "nkb control 123"


class Red(Exception):
    """A requirement the extension did not meet."""


class NotMeasured(Exception):
    """A control failed: the run cannot tell anything about the extension."""


# ---- the expected values --------------------------------------------------------------

def expected():
    """The first built-in pack, read the way Python reads TOML: its name, how
    many values it holds, and its first values in order - what one press of
    the shortcut after another types.

    The order of the packs is the list in the adapters' source, the one the
    extension's module is built from. The values are decoded by `tomllib`, not
    by the project's own reader, so the two meet only in the file.
    """
    listing = (ROOT / "crates" / "nkb-adapters" / "src" / "built_in.rs").read_text(encoding="utf-8")
    first = re.search(r'\("([a-z0-9-]+)",\s*include_str!', listing)
    if not first:
        raise NotMeasured("no pack found in built_in.rs")
    pack = tomllib.loads((ROOT / "packs" / (first.group(1) + ".toml")).read_text(encoding="utf-8"))
    values = [value.get("value") for value in pack["values"][:5]]
    if not all(isinstance(value, str) for value in values):
        raise NotMeasured("the first five values of %s are not all texts" % first.group(1))
    return {"name": pack["pack"]["name"], "total": len(pack["values"]), "values": values}


# ---- the page -------------------------------------------------------------------------

def serve():
    # The page names its encoding itself, in its first lines.
    files = {"/page.html": "text/html", "/page.js": "text/javascript"}

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            path = self.path.split("?", 1)[0]
            if path not in files:
                self.send_error(404)
                return
            body = (HERE / path.lstrip("/")).read_bytes()
            self.send_response(200)
            self.send_header("Content-Type", files[path])
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


# ---- the screen -----------------------------------------------------------------------

def display_taken(number):
    """Whether a running X server holds display `number`.

    A server writes its process number into the lock and takes the lock away
    when it ends. One that was killed leaves it behind, and Xvfb itself takes
    such a lock for free when the process in it is gone, so this does too.
    """
    try:
        holder = Path("/tmp/.X%d-lock" % number).read_text(encoding="ascii").strip()
    except FileNotFoundError:
        return False
    except (OSError, UnicodeDecodeError):
        return True
    return not holder.isdigit() or os.path.exists("/proc/%s" % holder)


def stop(processes):
    """Asks each process to end, so that Xvfb takes its lock away, and kills
    only one that has not ended after a few seconds."""
    for process in processes:
        process.terminate()
    for process in processes:
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()


def start_screen():
    """Xvfb on the first free display from :91, and openbox on it.

    From here on this process points at that display alone: on a desktop where
    another one is set (WSLg, for one), no browser of this test opens on it.
    """
    for number in range(91, 99):
        if not display_taken(number):
            break
    else:
        raise NotMeasured("no free display between :91 and :98")
    display = ":%d" % number
    xvfb = subprocess.Popen(["Xvfb", display, "-screen", "0", "1600x1000x24", "-nolisten", "tcp"],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    os.environ.pop("WAYLAND_DISPLAY", None)
    os.environ.update(DISPLAY=display, XDG_SESSION_TYPE="x11", MOZ_ENABLE_WAYLAND="0",
                      GDK_BACKEND="x11")
    for _ in range(50):
        if subprocess.run(["xdotool", "getdisplaygeometry"], capture_output=True).returncode == 0:
            break
        time.sleep(0.1)
    else:
        xvfb.kill()
        raise NotMeasured("Xvfb did not start on " + display)
    manager = subprocess.Popen(["openbox", "--sm-disable"], stdout=subprocess.DEVNULL,
                               stderr=subprocess.DEVNULL)
    time.sleep(0.5)
    return [manager, xvfb]


def xdo(*args):
    return subprocess.run(["xdotool", *args], capture_output=True, text=True, timeout=15).stdout.strip()


def bring_to_front(title):
    """Gives the browser window whose title holds `title` the keyboard."""
    for _ in range(50):
        found = xdo("search", "--onlyvisible", "--name", title).split()
        if found:
            xdo("windowactivate", "--sync", found[-1])
            time.sleep(0.3)
            return
        time.sleep(0.1)
    raise NotMeasured("no window titled %r" % title)


# ---- the browsers ---------------------------------------------------------------------

def downloaded(options):
    """Asks Selenium Manager for the browser itself, never one installed on the machine."""
    options.browser_version = "stable"
    os.environ["SE_FORCE_BROWSER_DOWNLOAD"] = "true"


def started(start, log):
    """A browser `start()` opened, or the reason it did not, with the end of its driver's log.

    A browser that does not start says nothing about the extension, so it is a
    run that measured nothing, not a failure of the extension.
    """
    from selenium.common.exceptions import WebDriverException

    try:
        return start()
    except WebDriverException as error:
        tail = ""
        if log.exists():
            tail = "\n".join(log.read_text(encoding="utf-8", errors="replace").splitlines()[-25:])
        raise NotMeasured("the browser did not start: %s\n%s"
                          % (str(error.msg or error).splitlines()[0], tail)) from None


def chrome(folder, profile):
    from selenium import webdriver
    from selenium.webdriver.chrome.service import Service

    options = webdriver.ChromeOptions()
    downloaded(options)
    for argument in ("--load-extension=%s" % folder, "--disable-extensions-except=%s" % folder,
                     # Chrome for Testing ignores --load-extension without this, as the branded
                     # Chrome does since 137 (measured with Chrome for Testing 158 on Windows).
                     "--disable-features=DisableLoadExtensionCommandLineSwitch",
                     "--ozone-platform=x11", "--no-first-run", "--no-default-browser-check",
                     "--user-data-dir=%s" % profile, "--window-position=0,0",
                     "--window-size=1400,900"):
        options.add_argument(argument)
    options.add_experimental_option("excludeSwitches", ["disable-extensions"])
    log = Path(profile) / "chromedriver.log"
    service = Service(log_output=str(log), service_args=["--verbose"])
    return started(lambda: webdriver.Chrome(options=options, service=service), log)


def firefox(folder, work):
    from selenium import webdriver
    from selenium.webdriver.firefox.service import Service

    options = webdriver.FirefoxOptions()
    downloaded(options)
    options.set_preference("browser.shell.checkDefaultBrowser", False)
    log = Path(work) / "geckodriver.log"
    service = Service(log_output=str(log))
    driver = started(lambda: webdriver.Firefox(options=options, service=service), log)
    driver.set_window_rect(0, 0, 1400, 900)
    driver.install_addon(str(folder), temporary=True)
    return driver


def chrome_extension(driver):
    """What Chrome says about the loaded extension, from its extensions page."""
    driver.get("chrome://extensions")
    time.sleep(1)
    raw = driver.execute_async_script("""
      const done = arguments[arguments.length - 1];
      chrome.developerPrivate.getExtensionsInfo({includeDisabled: true, includeTerminated: true})
        .then((all) => done(JSON.stringify(all.map((e) => ({id: e.id, state: e.state,
          warnings: e.installWarnings, errors: (e.manifestErrors || []).map((m) => m.message),
          commands: (e.commands || []).map((c) => [c.name, c.keybinding])})))))
        .catch((e) => done("ERR " + e));""")
    if raw.startswith("ERR"):
        raise NotMeasured("chrome://extensions did not answer: " + raw)
    found = json.loads(raw)
    if len(found) != 1:
        raise Red("Chrome lists %d extensions, not the one under test" % len(found))
    return found[0]


def chrome_set_shortcut(driver, extension_id, command, chord):
    """Sets a shortcut through the function the browser's shortcut page calls."""
    answer = driver.execute_async_script("""
      const done = arguments[arguments.length - 1];
      chrome.developerPrivate.updateExtensionCommand({extensionId: arguments[0],
        commandName: arguments[1], keybinding: arguments[2]})
        .then(() => done("ok")).catch((e) => done("ERR " + e));""", extension_id, command, chord)
    if answer != "ok":
        raise NotMeasured("Chrome did not set %s: %s" % (chord, answer))


# ---- the checks -----------------------------------------------------------------------

def field_value(driver, name):
    return driver.execute_script("return holds(arguments[0])", name)


def wait_for(read, wanted, seconds=8.0):
    deadline = time.monotonic() + seconds
    value = read()
    while value != wanted and time.monotonic() < deadline:
        time.sleep(0.2)
        value = read()
    return value


def until(read, seconds=5.0):
    """What `read()` gives once it gives something, or the last empty answer."""
    deadline = time.monotonic() + seconds
    value = read()
    while not value and time.monotonic() < deadline:
        time.sleep(0.2)
        value = read()
    return value


def wait_value(driver, name, wanted, seconds=8.0):
    return wait_for(lambda: field_value(driver, name), wanted, seconds)


def presses(values):
    """The fields pressed after the first, with what each must hold after.

    Each press that types goes on to the next value of the pack. The read-only
    field types nothing and the pack stays where it is: it comes before a
    field that changes, so the wait for that one also waits for the press on
    it, and it is looked at again at the end.
    """
    return [
        ("read-only", "kept"),
        # A limit the field declares cuts the value.
        ("five", values[1][:5]),
        # A frame of the page's own origin.
        ("frame", values[2]),
        # A closed shadow root, which a page's own code cannot see into.
        ("closed", values[3]),
    ]


def panel_rows(driver, address):
    """The panel's shortcut list as [chord, action] rows, once it is drawn."""
    driver.get(address)
    deadline = time.monotonic() + 5
    rows = []
    while len(rows) < 14 and time.monotonic() < deadline:
        time.sleep(0.2)
        rows = driver.execute_script(
            "const cells = [...document.querySelectorAll('.keys dt, .keys dd')]"
            ".map((cell) => cell.textContent);"
            "return cells.flatMap((cell, at) => at % 2 ? [] : [[cell, cells[at + 1]]]);")
    return rows


# The panel's look as the browser draws it under the extension's own content
# security policy: the ground is the program's surface colour only when the
# tokens' style sheet loaded, and the typeface is the one the extension carries.
PANEL_LOOK = """
const done = arguments[arguments.length - 1];
document.fonts.ready.then(() => done(JSON.stringify({
  ground: getComputedStyle(document.body).backgroundColor,
  faces: [...document.fonts].filter((face) => face.status === "loaded").map((face) => face.family),
})));
"""


def surface_colour():
    """The token `surface` as the browser reports a colour: `rgb(r, g, b)`."""
    tokens = (ROOT / "crates" / "nkb-gui" / "ui" / "tokens.slint").read_text(encoding="utf-8")
    hex_value = re.search(r"out property <color> surface: #([0-9A-Fa-f]{6});", tokens).group(1)
    return "rgb(%d, %d, %d)" % tuple(int(hex_value[at:at + 2], 16) for at in (0, 2, 4))


SHORTCUTS_PAGE = "chrome://extensions/shortcuts"


def opens_shortcuts_page(driver):
    """The panel's button under the list opens Chrome's page of shortcuts in a tab
    of its own, or the sentence that says what it did instead."""
    from selenium.webdriver.common.by import By

    panel = driver.current_window_handle
    before = set(driver.window_handles)
    driver.find_element(By.CSS_SELECTOR, '[data-does="change-shortcuts"]').click()
    opened = until(lambda: set(driver.window_handles) - before)
    try:
        for handle in opened:
            driver.switch_to.window(handle)
            if until(lambda: driver.current_url.startswith(SHORTCUTS_PAGE)):
                return None
            return "the button opened %s, not %s" % (driver.current_url, SHORTCUTS_PAGE)
        return "the button opened no tab"
    finally:
        for handle in opened:
            driver.switch_to.window(handle)
            driver.close()
        driver.switch_to.window(panel)


# A picture of Chrome's panel after the presses, beside the pictures of the
# gallery (panel_render.py).
LIVE_PANEL = ROOT / "target" / "tmp" / "extension-render" / "chrome-live-after-presses.png"

# The heading of the panel as the module's model draws it: the pack's name and
# where the tester stands in it.
PANEL_HEADING = """
const title = document.querySelector('header .title');
const counter = document.querySelector('header .counter');
return [title ? title.textContent : '', counter ? counter.textContent : ''];
"""


def panel_heading(driver, address, wanted):
    """The panel's title and counter once they are `wanted`, or as they stand
    after a few seconds: the panel draws when its module has loaded."""
    driver.get(address)
    return wait_for(lambda: driver.execute_script(PANEL_HEADING), wanted)


def panel_problems(driver, rows):
    """What is wrong with the panel the browser drew, one sentence each."""
    problems = []
    if len(rows) != 14:
        problems.append("the panel lists %d actions: %r" % (len(rows), rows))
    if ["Alt+Shift+N", "Type the value shown"] not in rows:
        problems.append("the panel does not show Alt+Shift+N beside its action: %r" % rows)
    look = json.loads(driver.execute_async_script(PANEL_LOOK))
    if look["ground"] != surface_colour():
        problems.append("the panel's ground is %s, not the token surface %s"
                        % (look["ground"], surface_colour()))
    if not any("DejaVu Sans Mono" in face for face in look["faces"]):
        problems.append("the panel did not load the typeface of values: %r" % look["faces"])
    wrong = opens_shortcuts_page(driver)
    if wrong:
        problems.append(wrong)
    return problems


def press_and_check(driver, page, values, log):
    driver.get(page)
    bring_to_front("nkb-extension-test")
    # Control A: keys reach the browser.
    driver.find_element("id", CONTROL_ID).click()
    xdo("type", "--delay", "40", TYPED)
    got = wait_value(driver, CONTROL_ID, TYPED)
    if got != TYPED:
        raise NotMeasured("control A: typed %r, the field holds %r" % (TYPED, got))
    driver.find_element("id", FIELD_ID).click()
    # Control B: nothing is in the field before the press.
    if field_value(driver, FIELD_ID) != "":
        raise NotMeasured("control B: the field is not empty before the press")
    xdo("key", "--clearmodifiers", "alt+shift+n")
    got = wait_value(driver, FIELD_ID, values[0])
    log("press: the field holds %r" % got)
    if got != values[0]:
        raise Red("Alt+Shift+N typed %r, the pack opens with %r" % (got, values[0]))

    problems = []
    for name, wanted in presses(values):
        driver.execute_script("focusOn(arguments[0])", name)
        xdo("key", "--clearmodifiers", "alt+shift+n")
        got = wait_value(driver, name, wanted)
        log("press in %s: it holds %r" % (name, got))
        if got != wanted:
            problems.append("%s holds %r, not %r" % (name, got, wanted))
    # A date field takes no text: the fifth value goes in the way a page's code
    # puts it, and the page hears the events the extension sends from its world.
    driver.execute_script("focusOn('date')")
    xdo("key", "--clearmodifiers", "alt+shift+n")
    heard = wait_for(lambda: driver.execute_script("return heardOnDate()"), ["input", "change"])
    log("press in date: it heard %r and holds %r" % (heard, field_value(driver, "date")))
    if heard != ["input", "change"]:
        problems.append("the date field heard %r" % heard)
    if field_value(driver, "read-only") != "kept":
        problems.append("the read-only field changed to %r" % field_value(driver, "read-only"))
    if problems:
        raise Red("; ".join(problems))


def run_chrome(folder, page, expected, log):
    profile = tempfile.mkdtemp(prefix="nkb-ext-chrome-")
    try:
        driver = chrome(folder, profile)
    except NotMeasured:
        shutil.rmtree(profile, ignore_errors=True)
        raise
    try:
        log("Chrome %s" % driver.capabilities.get("browserVersion", "?"))
        info = chrome_extension(driver)
        if info["errors"] or info["warnings"]:
            raise Red("Chrome reports %r %r" % (info["errors"], info["warnings"]))
        assigned = dict(info["commands"])
        given = ["%s=%s" % (k, v) for k, v in sorted(assigned.items()) if v]
        log("assigned by Chrome from the manifest: %s" % (", ".join(given) or "none"))
        if not assigned.get("next-value"):
            chrome_set_shortcut(driver, info["id"], "next-value", "Alt+Shift+N")
        panel = "chrome-extension://%s/panel.html" % info["id"]
        rows = panel_rows(driver, panel)
        problems = panel_problems(driver, rows)
        # The module draws the panel: the pack the first press types from.
        heading = panel_heading(driver, panel, [expected["name"], "0 / %d" % expected["total"]])
        log("panel before the presses: %r" % heading)
        if heading[0] != expected["name"]:
            problems.append("the panel is headed %r, not the first pack %r" % (heading, expected["name"]))
        if problems:
            raise Red("\n  ".join(problems))
        press_and_check(driver, page, expected["values"], log)
        # Five presses typed, one did not: the panel reads what the background
        # kept of the presses in the page.
        counter = "5 / %d" % expected["total"]
        heading = panel_heading(driver, panel, [expected["name"], counter])
        log("panel after the presses: %r" % heading)
        if heading[1] != counter:
            raise Red("after five values the panel counts %r, not %r" % (heading[1], counter))
        # The panel the presses left, to look at: its bands come from the
        # module, with the words of the browser.
        driver.execute_script("document.querySelector('[data-does=\"fold-report\"]')?.click()")
        until(lambda: driver.execute_script("return Boolean(document.querySelector('pre.report'))"))
        LIVE_PANEL.parent.mkdir(parents=True, exist_ok=True)
        driver.save_screenshot(str(LIVE_PANEL))
        log("the panel after the presses: %s" % LIVE_PANEL)
    finally:
        driver.quit()
        shutil.rmtree(profile, ignore_errors=True)


def run_firefox(folder, page, expected, log):
    work = tempfile.mkdtemp(prefix="nkb-ext-firefox-")
    try:
        driver = firefox(folder, work)
        try:
            log("Firefox %s" % driver.capabilities.get("browserVersion", "?"))
            # The panel is not opened here: geckodriver refuses to navigate to a
            # page of an extension ("not allowed in this context", Firefox 161).
            press_and_check(driver, page, expected["values"], log)
        finally:
            driver.quit()
    finally:
        shutil.rmtree(work, ignore_errors=True)


RUNS = {"chrome": run_chrome, "firefox": run_firefox}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--browsers", default="chrome,firefox")
    parser.add_argument("--extension", type=Path, default=ROOT / "target" / "extension",
                        help="the folder build.py wrote (default: target/extension)")
    args = parser.parse_args(argv)
    if not sys.platform.startswith("linux"):
        print("NOT MEASURED: this test needs Linux, with Xvfb, openbox and xdotool")
        return 2
    pack = expected()
    processes = start_screen()
    server = serve()
    page = "http://127.0.0.1:%d/page.html" % server.server_address[1]
    verdict = 0
    try:
        for browser in args.browsers.split(","):
            def log(line, browser=browser):
                print("%s: %s" % (browser, line), flush=True)
            try:
                RUNS[browser](args.extension / browser, page, pack, log)
                log("PASS")
            except Red as red:
                log("FAIL: %s" % red)
                verdict = max(verdict, 1)
            except NotMeasured as why:
                log("NOT MEASURED: %s" % why)
                verdict = 2
    finally:
        server.shutdown()
        stop(processes)
    return verdict


if __name__ == "__main__":
    sys.exit(main())
