"""What the tests of the extension in a real browser share.

Where the repository is, the two outcomes of a run that are not a pass, the
browsers themselves - downloaded by Selenium Manager, never one installed on
the machine - and, for the tests that press a browser's own shortcuts
(browser.py), a screen without a monitor: an X server without a screen (Xvfb)
with a window manager (openbox), and keys sent by `xdotool` through the X
server's test extension.
"""

import argparse
import contextlib
import http.server
import json
import os
import shutil
import subprocess
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class Red(Exception):
    """A requirement the extension did not meet."""


class NotMeasured(Exception):
    """A control failed: the run cannot tell anything about the extension."""


# ---- waiting --------------------------------------------------------------------------

def wait_for(read, wanted, seconds=8.0):
    """What `read()` gives once it gives `wanted`, or the last answer after `seconds`."""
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


# ---- the screen -----------------------------------------------------------------------

def display_holder(number):
    """The process number in the lock of display `number`: empty with no lock, and "?" for a
    lock that cannot be read."""
    try:
        return Path("/tmp/.X%d-lock" % number).read_text(encoding="ascii").strip()
    except FileNotFoundError:
        return ""
    except (OSError, UnicodeDecodeError):
        return "?"


def display_taken(number):
    """Whether a running X server holds display `number`.

    A server writes its process number into the lock and takes the lock away
    when it ends. One that was killed leaves it behind, and Xvfb itself takes
    such a lock for free when the process in it is gone, so this does too.
    """
    holder = display_holder(number)
    if not holder:
        return False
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


def own_xvfb(number):
    """Xvfb on display `number`, or nothing when another server took that display first: two
    tests started together pick the same free number, and the one whose server ends then would
    take the screen from under the other. The lock says whose the display is."""
    xvfb = subprocess.Popen(["Xvfb", ":%d" % number, "-screen", "0", "1600x1000x24", "-nolisten", "tcp"],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for _ in range(50):
        if xvfb.poll() is not None:
            return None
        if display_holder(number) == str(xvfb.pid) \
                and subprocess.run(["xdotool", "getdisplaygeometry"], capture_output=True).returncode == 0:
            return xvfb
        time.sleep(0.1)
    stop([xvfb])
    return None


def start_screen():
    """Xvfb on the first free display from :91, and openbox on it.

    From here on this process points at that display alone: on a desktop where
    another one is set (WSLg, for one), no browser of this test opens on it.
    """
    os.environ.pop("WAYLAND_DISPLAY", None)
    os.environ.update(XDG_SESSION_TYPE="x11", MOZ_ENABLE_WAYLAND="0", GDK_BACKEND="x11")
    for number in range(91, 99):
        if display_taken(number):
            continue
        os.environ["DISPLAY"] = ":%d" % number
        xvfb = own_xvfb(number)
        if xvfb:
            break
    else:
        raise NotMeasured("Xvfb started on no display between :91 and :98")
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
    """Asks Selenium Manager for the browser itself, never one installed on the
    machine: the stable release, or the one Selenium Manager's own variable
    `SE_BROWSER_VERSION` names (`150`, `153`), to try the oldest release the
    manifest admits."""
    options.browser_version = os.environ.get("SE_BROWSER_VERSION") or "stable"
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


def chrome(folder, profile, arguments=()):
    """Chrome for Testing in a window, with the extension in `folder` loaded unpacked."""
    from selenium import webdriver
    from selenium.webdriver.chrome.service import Service

    return chromium(webdriver.ChromeOptions(), webdriver.Chrome, Service, folder, profile, arguments)


def edge(folder, profile, arguments=()):
    """Microsoft Edge in a window, with the Chrome folder of the extension
    loaded unpacked - the file the Edge Add-ons store takes is Chrome's."""
    from selenium import webdriver
    from selenium.webdriver.edge.service import Service

    return chromium(webdriver.EdgeOptions(), webdriver.Edge, Service, folder, profile, arguments)


def chromium(options, driver, Service, folder, profile, arguments):
    downloaded(options)
    for argument in ("--load-extension=%s" % folder, "--disable-extensions-except=%s" % folder,
                     # Chrome for Testing ignores --load-extension without this, as the branded
                     # Chrome does since 137 (measured with Chrome for Testing 158 on Windows).
                     "--disable-features=DisableLoadExtensionCommandLineSwitch",
                     "--ozone-platform=x11", "--no-first-run", "--no-default-browser-check",
                     "--user-data-dir=%s" % profile, "--window-position=0,0",
                     "--window-size=1400,900", *arguments):
        options.add_argument(argument)
    options.add_experimental_option("excludeSwitches", ["disable-extensions"])
    log = Path(profile) / "driver.log"
    service = Service(log_output=str(log), service_args=["--verbose"])
    return started(lambda: driver(options=options, service=service), log)


def firefox(folder, work, preferences=None, system_access=False):
    """Firefox in a window, with the extension in `folder` installed for this
    run, and the id Firefox gave the extension.

    With `system_access`, the driver may also run a script in the browser's
    own window (its chrome context), which Firefox allows only when the driver
    is started so.
    """
    from selenium import webdriver
    from selenium.webdriver.firefox.service import Service

    options = webdriver.FirefoxOptions()
    downloaded(options)
    options.set_preference("browser.shell.checkDefaultBrowser", False)
    for name, value in (preferences or {}).items():
        options.set_preference(name, value)
    log = Path(work) / "geckodriver.log"
    service = Service(log_output=str(log),
                      service_args=["--allow-system-access"] if system_access else [])
    driver = started(lambda: webdriver.Firefox(options=options, service=service), log)
    driver.set_window_rect(0, 0, 1400, 900)
    return driver, driver.install_addon(str(folder), temporary=True)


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


# ---- pages without the extension ------------------------------------------------------

HERE = Path(__file__).resolve().parent
# The pages name their encoding themselves, in their first lines.
TYPES = {".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm"}
# What a frame of another origin holds: this server under another name.
FRAME = b"<!doctype html><title>other</title><input>"


def serve_pages(pages, built, scripts):
    """Serves the test pages `pages`, and beside them `scripts` of the built extension in `built`."""
    files = {name: HERE / name for name in pages}
    files.update({name: built / name for name in scripts})

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            name = self.path.split("?", 1)[0].lstrip("/")
            if name == "frame.html":
                body, kind = FRAME, TYPES[".html"]
            elif name in files:
                body, kind = files[name].read_bytes(), TYPES[files[name].suffix]
            else:
                self.send_error(404)
                return
            self.send_response(200)
            self.send_header("Content-Type", kind)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def headless_chrome(work):
    from selenium import webdriver
    from selenium.webdriver.chrome.service import Service

    options = webdriver.ChromeOptions()
    downloaded(options)
    for argument in ("--headless=new", "--no-first-run", "--no-default-browser-check",
                     "--user-data-dir=%s" % work, "--window-size=1200,900"):
        options.add_argument(argument)
    log = Path(work) / "chromedriver.log"
    return started(lambda: webdriver.Chrome(options=options, service=Service(log_output=str(log))),
                   log)


def headless_firefox(work):
    from selenium import webdriver
    from selenium.webdriver.firefox.service import Service

    options = webdriver.FirefoxOptions()
    downloaded(options)
    options.add_argument("-headless")
    log = Path(work) / "geckodriver.log"
    return started(lambda: webdriver.Firefox(options=options, service=Service(log_output=str(log))),
                   log)


HEADLESS = {"chrome": headless_chrome, "firefox": headless_firefox}


@contextlib.contextmanager
def headless(browser, log):
    """A driver of `browser` without a screen, which quits and leaves nothing on the disk."""
    work = tempfile.mkdtemp(prefix="nkb-browser-")
    try:
        driver = HEADLESS[browser](work)
        try:
            log(driver.capabilities.get("browserVersion", "?"))
            yield driver
        finally:
            driver.quit()
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ---- the run --------------------------------------------------------------------------

def in_every_browser(browsers, run):
    """Calls `run(browser, log)` for each name in `browsers`, one after another, and gives the
    exit code of them all: 1 where one was red, 2 where one measured nothing, 0 where all of
    them passed. A red one counts whatever the others did: a fault stays found where another
    browser did not start."""
    verdict = 0
    for browser in browsers.split(","):
        def log(line, browser=browser):
            print("%s: %s" % (browser, line), flush=True)
        try:
            run(browser, log)
            log("PASS")
        except Red as red:
            log("FAIL:\n  %s" % red)
            verdict = 1
        except NotMeasured as why:
            log("NOT MEASURED: %s" % why)
            verdict = verdict or 2
    return verdict


def run_pages(doc, page, pages, scripts, cases, argv):
    """Runs `cases(browser, driver, address, show, log)` on `page` in each browser without a
    screen, and gives the exit code (`in_every_browser`)."""
    parser = argparse.ArgumentParser(description=doc.split("\n\n")[0])
    parser.add_argument("--browsers", default="chrome,firefox")
    parser.add_argument("--extension", type=Path, default=ROOT / "target" / "extension" / "chrome",
                        help="a folder build.py wrote (default: target/extension/chrome)")
    parser.add_argument("--show", action="store_true", help="print every answer")
    args = parser.parse_args(argv)
    server = serve_pages(pages, args.extension, scripts)
    address = "http://127.0.0.1:%d/%s" % (server.server_address[1], page)

    def run(browser, log):
        with headless(browser, log) as driver:
            cases(browser, driver, address, args.show, log)

    try:
        return in_every_browser(args.browsers, run)
    finally:
        server.shutdown()
