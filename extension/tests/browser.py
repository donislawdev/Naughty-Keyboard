"""The extension in Chrome and in Firefox, pressed the way a tester presses it.

    python extension/tests/browser.py [--browsers chrome,firefox,edge] [--extension DIR]

Edge, when asked for, runs everything Chrome runs, with Chrome's folder - the
file the Edge Add-ons store takes. `SE_BROWSER_VERSION=150` (Selenium Manager's
own variable) runs a release other than the stable one, such as the oldest the
manifest admits. Below Chrome 150 the keys `xdotool` sends do not reach a field
of the page under Xvfb (measured 2026-12-14 on 116 to 149), so the test cannot
say anything about those releases.

Loads the folders `extension/build.py` wrote, opens a page with a field, puts the
caret in the field and presses the extension's shortcuts on a real keyboard as
far as the browser can tell: an X server without a screen (Xvfb) with a window
manager (openbox), and the keys sent by `xdotool` through the X server's test
extension. A browser's own shortcuts, an extension's among them, live in the
browser's window and not in the page, so nothing short of a window and a key
press reaches them, and that press is also what gives the extension the page
(the `activeTab` permission).

What it requires:

- the extension loads in each browser, with no error and no warning in Chrome,
- the side panel lists all fourteen actions (in Chrome: geckodriver opens no page
  of an extension, so Firefox's panel waits for the tests of the panel itself),
- `Alt+Shift+N` types the first value of the first built-in pack into the field,
  exactly - the value read from the pack file by Python, not by the extension,
- and each press after it, with the focus elsewhere on the same page, the next
  value of the pack: cut at the limit of a field that declares one, into a
  frame of the page's origin and behind a closed shadow root, and into a date
  field with the events the page hears - while a read-only field is left alone
  and the pack stays where it was,
- on a second page, of another origin and not a secure context, the presses go
  on from where the first page left the pack: repeat, back one and type it,
  back one, skip, start over - each value typed the one the program's sequence
  types, and each press that types nothing leaving the field alone,
- copy report block puts on the clipboard the block of the value that went out
  last, read from the X clipboard by `xclip`, not by the browser: how it went
  in, what the field kept, what the page said of the field, and the browser,
  the page and the field by the name the page gives it,
- what a page says of a field later than the press is read again: copy report
  block pressed after the focus left a field the page checks on leaving says
  the page marked it invalid, with its error message, and in Chrome the panel
  keeps what a page that checks after a pause in the typing said half a second
  after the value went in, and its Copy of the report block asks the page
  again,
- a page that hangs on the value typed into it keeps the extension waiting only
  so long: copy report block, pressed in another tab while the page still hangs,
  copies the block of that value and says the page gave no answer, and once the
  page wakes up the block says what the field kept,
- in Chrome, the panel's counter says where the presses left the pack, and the
  same shortcut opens the side panel and closes it,
- in Chrome, a click on the panel's Copy of the next value and on its Copy of
  the value sent last puts on the clipboard the text of the value the button
  names, read from the pack file by Python - over a text the test put there
  first, so a click that copies nothing is seen,
- in Chrome, About at the panel's foot opens the About window over the panel
  and Esc closes it, the keyboard back on its link, and GitHub opens a tab of
  its own at the repository the workspace manifest names,
- in Chrome, the pack's name in the panel opens "Find a value" with the
  keyboard on its query line, Escape closes it and gives the keyboard back to
  the name, and a query typed on the keyboard and Enter make the selected value
  of another pack the one the next press in a page types - the value read from
  the pack file by Python - and the window opened again folds it as recent,
- the shortcut of "Find a value", pressed with the caret in a page's field,
  opens the side panel on the window, and a query typed and Enter choose there
  and leave the field alone: in Chrome straight after the shortcut that opens
  the panel, and after one click on the window where it shows in a panel open
  already, in Firefox after a click on its query line, where the window says
  to click - the keyboard stays in the page,
- in Chrome, the same shortcut pressed in a field with `maxlength="5"` and in a
  number field with `min="1" max="10"` makes the window offer that rule - its
  row named by Python from the page, not by the extension - the row opens the
  generator window on it, a key moves the value to start from and Enter uses
  the values: the next press in a page types the value that row names. In the
  number's window Tab reaches the decimal sign, an arrow changes it with the
  keyboard still there, and the arrow back changes it again. (Firefox's sidebar
  cannot be read, and the field is read there by the same script.)
- in Chrome, "Import a folder" in the pack folder window of "Find a value"
  imports a folder of about 1 MiB written here: a pack of its own, a pack named
  like a built-in one that does not load, a file that is no pack and a pack in
  a subfolder. The window counts the two packs, names the broken one with the
  lines of `nkb lint` about it and offers to forget them, a value of the
  imported pack chosen in "Find a value" is what the next press types - in the
  same page and in a fresh one - and after "Forget these packs" the panel says
  the imported pack is not offered any more. The folder picker does not open
  on a screen with no monitor, so the test answers it through ChromeDriver
  with the browser's own dialog held back.
- in Chrome, Tools at the panel's foot opens the Tools window over the panel. A
  text put on the clipboard by `xclip` and pasted with the keyboard is listed
  character by character as it was there - a CR LF as its two characters and a
  character nobody sees by its name, held against a list written here. A key
  types after it, the comparison of two pasted texts says what they differ
  in, Esc closes the window, and opened again it still holds the texts.

- "Check the form" in the side panel, the real one beside the page and clicked
  with the mouse: a page the browser has not let the extension into is said to
  need a shortcut, and that shortcut starts the check. Every field of the form
  gets a value and no other does, the page submits nothing, Copy gives the
  ticket, the next check types other values, "Put back" gives each field what
  it held, and a page that hangs on a value stops the check, which is said while
  it hangs (whole_form.py).

The many cases of the field adapter run in fields.py, without the extension:
here the content script runs in the extension's own world, which is what these
few cases are for.

Three controls run first, and without them the run means nothing (exit code 2):

- A: `xdotool type` into a field gives exactly what was typed, so key presses
  reach the browser at all.
- B: the field is still empty before the first press, so the value comes from
  the press and from nothing else.
- C: `xclip` reads back what it put on the clipboard, so the clipboard read
  after copy report block is the one the browser wrote.

Chrome does not assign the suggested `Alt+Shift+N`, `P`, `R` and `B` on Linux,
where they are Chrome's own shortcuts, nor any shortcut it is not offered. The
test sets each one the way a tester sets it on the browser's shortcut page,
through the same function of that page, and says what Chrome had assigned
before. Firefox assigns every shortcut it is offered, but not `Alt+Shift+B` and
`S`, which open its menus: the test gives those two other keys, through the
function of Firefox's own page of shortcuts.

Needs Xvfb, openbox, xdotool and xclip on the path, and `pip install -r
extension/tests/requirements.txt`. The browsers and their drivers come from
Selenium Manager: Chrome for Testing, because the branded Chrome no longer loads
an extension from the command line, Firefox, and Edge. Linux only.
"""

import argparse
import http.server
import json
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import tomllib
from pathlib import Path

from kit import (ROOT, NotMeasured, Red, bring_to_front, chrome, chrome_extension, chrome_set_shortcut,
                 edge, firefox, start_screen, stop, until, wait_for, xdo)
from whole_form import ChromePanel, FirefoxPanel, whole_form

HERE = Path(__file__).resolve().parent

FIELD_ID = "field"
CONTROL_ID = "control"
TYPED = "nkb control 123"
TITLE = "nkb-extension-test"

# A name of the test's own machine that is not `localhost`, so a page served
# under it is not a secure context: each browser sends it to 127.0.0.1.
INSECURE_HOST = "nkb.test"

# The actions the test presses, with the letter of the program's table each
# answers to, in the family `Alt+Shift` (`D209` point 7).
LETTERS = {
    "next-value": "N", "previous-value": "P", "repeat-last": "R", "skip-value": "S",
    "back-one-value": "A", "restart-pack": "0", "copy-report": "B", "toggle-visibility": "H",
    "next-pack": "X", "previous-pack": "Z", "open-packs": "Space",
}
# The one action the extension leaves to the tester in Firefox: `Alt+Shift+H`
# opens its Help menu (crates/nkb-web/src/firefox_keys.rs).
FIREFOX_CHOSEN = {"toggle-visibility": "Alt+Shift+K"}

# A press that types nothing leaves nothing in the page to wait for: the test
# waits this long for the background to keep what the press left, because a
# press that comes while the last one still runs is dropped (`W1`).
SETTLE = 0.8

# The name each browser gives itself in the report block, by the name Selenium
# gives it. Chrome for Testing lists no brand of its own beside Chromium.
BRANDS = {"chrome": "Chromium", "firefox": "Firefox", "MicrosoftEdge": "Microsoft Edge"}


# ---- the expected values --------------------------------------------------------------

def built_in():
    """The ids of the built-in packs, in the order of the list in the adapters'
    source, the one the extension's module is built from."""
    source = (ROOT / "crates" / "nkb-adapters" / "src" / "built_in.rs").read_text(encoding="utf-8")
    listing = re.search(r"= carried!\[\n(.*?)\n\];", source, re.DOTALL)
    listed = re.findall(r'^ +"([a-z0-9-]+)",$', listing[1] if listing else "", re.MULTILINE)
    files = len(list((ROOT / "packs").glob("*.toml")))
    if len(listed) != files:
        raise NotMeasured("read %d pack names from built_in.rs, but packs/ holds %d files"
                          % (len(listed), files))
    return listed


def read_pack(pack_id):
    """A built-in pack's file, decoded by `tomllib`, not by the project's own
    reader, so the two meet only in the file."""
    return tomllib.loads((ROOT / "packs" / (pack_id + ".toml")).read_text(encoding="utf-8"))


def expected(at=0):
    """The built-in pack at `at` on the list, the first by default, read the way
    Python reads TOML: its id, name and version, how many values it holds, and
    its first values in order - what one press of the shortcut after another
    types.
    """
    listed = built_in()
    if len(listed) <= at:
        raise NotMeasured("built_in.rs lists %d packs, not %d" % (len(listed), at + 1))
    pack = read_pack(listed[at])
    values = [value.get("value") for value in pack["values"][:7]]
    if not all(isinstance(value, str) for value in values):
        raise NotMeasured("the first seven values of %s are not all texts" % listed[at])
    return {"id": pack["pack"]["id"], "name": pack["pack"]["name"], "version": pack["pack"]["version"],
            "total": len(pack["values"]), "values": values,
            "ids": [value["id"] for value in pack["values"][:7]]}


# ---- the page -------------------------------------------------------------------------

def serve():
    # The page names its encoding itself, in its first lines. A request names
    # one of these and is answered with a file named here, never with a path
    # taken from the request.
    files = {"/page.html": ("page.html", "text/html"), "/page.js": ("page.js", "text/javascript"),
             "/form.html": ("form.html", "text/html")}

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            served = files.get(self.path.split("?", 1)[0])
            if served is None:
                self.send_error(404)
                return
            name, kind = served
            body = (HERE / name).read_bytes()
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


# ---- the keys -------------------------------------------------------------------------

def press(keys, action):
    """Presses the keys of `action`, named as xdotool names them: `alt+shift+n`."""
    xdo("key", "--clearmodifiers", keys[action].lower())


def chrome_keys(driver, info):
    """Sets the keys of every action the test presses that Chrome did not
    assign, and gives the keys of all of them."""
    assigned = dict(info["commands"])
    keys = {}
    for action, letter in LETTERS.items():
        keys[action] = assigned.get(action) or "Alt+Shift+" + letter
        if not assigned.get(action):
            chrome_set_shortcut(driver, info["id"], action, keys[action])
    return keys


def firefox_keys(driver, addon):
    """Gives the action the extension leaves without keys in Firefox some,
    through the function Firefox's own page of shortcuts calls
    (`about:addons`, Manage Extension Shortcuts), and the keys Firefox lists
    for every action the test presses."""
    for action, keys in FIREFOX_CHOSEN.items():
        with driver.context(driver.CONTEXT_CHROME):
            answer = driver.execute_async_script("""
              const done = arguments[arguments.length - 1];
              const extension = WebExtensionPolicy.getByID(arguments[0])?.extension;
              if (!extension?.shortcuts) {
                done("ERR the extension is not running");
                return;
              }
              extension.shortcuts.updateCommand({name: arguments[1], shortcut: arguments[2]})
                .then(() => done("ok"), (e) => done("ERR " + e));""", addon, action, keys)
        if answer != "ok":
            raise NotMeasured("Firefox did not set %s: %s" % (keys, answer))
    with driver.context(driver.CONTEXT_CHROME):
        listed = json.loads(driver.execute_async_script("""
          const done = arguments[arguments.length - 1];
          WebExtensionPolicy.getByID(arguments[0]).extension.shortcuts.allCommands()
            .then((all) => done(JSON.stringify(all.map((c) => [c.name, c.shortcut || ""]))));""", addon))
    keys = {action: shortcut for action, shortcut in listed if action in LETTERS}
    unset = sorted(action for action in LETTERS if not keys.get(action))
    if unset:
        raise Red("Firefox gives no keys to %s" % ", ".join(unset))
    return keys


# ---- the clipboard --------------------------------------------------------------------

class Clipboard:
    """The X clipboard through xclip: what the test puts there stays as long as
    the xclip that holds it, until another program takes the clipboard."""

    def __init__(self):
        self.holders = []

    def put(self, text):
        holder = subprocess.Popen(["xclip", "-selection", "clipboard", "-i", "-quiet"],
                                  stdin=subprocess.PIPE, stdout=subprocess.DEVNULL,
                                  stderr=subprocess.DEVNULL)
        holder.stdin.write(text.encode("utf-8"))
        holder.stdin.close()
        self.holders.append(holder)
        time.sleep(0.3)

    def read(self):
        got = subprocess.run(["xclip", "-selection", "clipboard", "-o"], capture_output=True, timeout=10)
        return got.stdout.decode("utf-8", errors="replace") if got.returncode == 0 else ""

    def close(self):
        stop(self.holders)


def check_clipboard(clipboard):
    """Control C."""
    clipboard.put("nkb control C")
    if until(clipboard.read) != "nkb control C":
        raise NotMeasured("control C: xclip did not read back what it put on the clipboard")


# ---- the checks -----------------------------------------------------------------------

def field_value(driver, name):
    return driver.execute_script("return holds(arguments[0])", name)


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


def walk(values):
    """The presses on the second page, with what the field must hold after
    each: the value the program's sequence types, or None for a press that
    types nothing. The first page left the pack after its fifth value.
    """
    return [
        # The value that went out last, again: the counter stays.
        ("repeat-last", values[4]),
        # The value before it, typed: the pack steps back to it.
        ("previous-value", values[3]),
        # One back without typing, so the next press types the same again.
        ("back-one-value", None),
        ("next-value", values[3]),
        # Two values skipped without typing: the fifth and the sixth.
        ("skip-value", None),
        ("skip-value", None),
        ("next-value", values[6]),
        # The pack from its start.
        ("restart-pack", None),
        ("next-value", values[0]),
    ]


def first_page(driver, page, keys, values, log):
    driver.get(page)
    bring_to_front(TITLE)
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
    press(keys, "next-value")
    got = wait_value(driver, FIELD_ID, values[0])
    log("press: the field holds %r" % got)
    if got != values[0]:
        raise Red("%s typed %r, the pack opens with %r" % (keys["next-value"], got, values[0]))

    problems = []
    for name, wanted in presses(values):
        driver.execute_script("focusOn(arguments[0])", name)
        press(keys, "next-value")
        got = wait_value(driver, name, wanted)
        log("press in %s: it holds %r" % (name, got))
        if got != wanted:
            problems.append("%s holds %r, not %r" % (name, got, wanted))
    # A date field takes no text: the fifth value goes in the way a page's code
    # puts it, and the page hears the events the extension sends from its world.
    driver.execute_script("focusOn('date')")
    press(keys, "next-value")
    heard = wait_for(lambda: driver.execute_script("return heardOnDate()"), ["input", "change"])
    log("press in date: it heard %r and holds %r" % (heard, field_value(driver, "date")))
    if heard != ["input", "change"]:
        problems.append("the date field heard %r" % heard)
    if field_value(driver, "read-only") != "kept":
        problems.append("the read-only field changed to %r" % field_value(driver, "read-only"))
    if problems:
        raise Red("; ".join(problems))
    time.sleep(SETTLE)


def second_page(driver, page, keys, values, log):
    """The walk through the pack on another page, from where the first page
    left it: what went wrong, one sentence each."""
    driver.get(page)
    bring_to_front(TITLE)
    driver.find_element("id", FIELD_ID).click()
    problems = []
    for action, wanted in walk(values):
        before = field_value(driver, FIELD_ID)
        if wanted is not None:
            driver.execute_script("empty(arguments[0])", FIELD_ID)
        press(keys, action)
        if wanted is None:
            time.sleep(SETTLE)
            got, wanted = field_value(driver, FIELD_ID), before
        else:
            got = wait_value(driver, FIELD_ID, wanted)
            time.sleep(SETTLE)
        log("%s on the second page: the field holds %r" % (keys[action], got))
        if got != wanted:
            problems.append("after %s the field holds %r, not %r" % (keys[action], got, wanted))
    return problems


def report_copied(driver, keys, clipboard, pack, page, log):
    """Copy report block, pressed on the second page, `page`: the block of the
    value the walk typed last, the first of the pack, is what the clipboard
    holds. What went wrong, one sentence each."""
    driver.find_element("id", FIELD_ID).click()
    clipboard.put("nkb before the report block")
    press(keys, "copy-report")
    wanted = "Value:     %s/%s @ pack %s" % (pack["id"], pack["ids"][0], pack["version"])
    got = wait_for(lambda: clipboard.read().split("\n", 1)[0], wanted)
    log("%s: the clipboard opens with %r" % (keys["copy-report"], got))
    time.sleep(SETTLE)
    if got != wanted:
        return ["after %s the clipboard opens with %r, not %r" % (keys["copy-report"], got, wanted)]
    # The value went in whole, typed in place of what the field held, and the
    # target is the browser as it names itself, the page and the field as the
    # page names it.
    dot = " %s " % chr(0xB7)
    browser = "%s %s" % (BRANDS[driver.capabilities["browserName"]],
                         driver.capabilities["browserVersion"].split(".")[0])
    lines = {
        "Delivery:": "Delivery:  typed as one edit in place of everything the field held"
                     + dot + "one input event and no key events",
        "Kept:": "Kept:      the whole value",
        # The field says nothing of itself: read when the value went in, or
        # again when the block was copied.
        "Page said:": re.compile(re.escape(
            "Page said: nothing - the field is not marked invalid and has no error message"
            " or description" + dot + "read ") + r"(as the value went in|\d+(\.\d)? s after the value went in)$"),
        "Target:": "Target:    " + dot.join([browser, page, 'field "Value"',
                                             'input type="text" id="%s"' % FIELD_ID]),
    }
    return block_problems(clipboard.read(), lines, log)


def block_problems(block, lines, log):
    """Each line of the report block `block` that is not the one `lines` holds
    for its label - the line itself, or a pattern of it."""
    problems = []
    for label, line in lines.items():
        got = next((each for each in block.split("\n") if each.startswith(label)), None)
        log("the block says %r" % got)
        fits = line.match(got or "") if isinstance(line, re.Pattern) else got == line
        if not fits:
            wanted = line.pattern if isinstance(line, re.Pattern) else line
            problems.append("the block says %r, not %r" % (got, wanted))
    return problems


def page_said_line(text):
    """The `Page said:` line of the report block: whether the page marks the
    field invalid, its error message `text`, and a time it was read after the
    value went in."""
    dot = " %s " % chr(0xB7)
    return re.compile(re.escape("Page said: marked invalid" + dot + 'error message "%s"' % text + dot
                                + "read ") + r"\d+(\.\d)? s after the value went in$")


def page_answered_later(driver, keys, clipboard, page, log):
    """A value typed into a field the page checks when the focus leaves it, the
    focus moved to another field, copy report block pressed: the block says the
    page marked the field invalid, with its message - read again after the
    value went in, since the press read nothing of it. What went wrong, one
    sentence each."""
    driver.get(page)
    driver.execute_script("focusOn('on-leave')")
    press(keys, "next-value")
    log("%s in the field checked on leaving: %r"
        % (keys["next-value"], until(lambda: field_value(driver, "on-leave"))))
    time.sleep(SETTLE)
    driver.find_element("id", CONTROL_ID).click()
    clipboard.put("nkb before the page's answer")
    press(keys, "copy-report")
    wait_for(lambda: clipboard.read().startswith("Value:"), True)
    time.sleep(SETTLE)
    return block_problems(clipboard.read(), {"Page said:": page_said_line("Checked on leaving.")}, log)


# How long the page of `page_that_hangs` hangs on the value typed into it:
# well past the time the extension waits for a page (PAGE_WAIT_MS in
# background.js), so that the block can be copied in between.
HANGS_SECONDS = 11
EXTENSION_WAITS_SECONDS = 5

HANG_ON_INPUT = """
const ms = arguments[1];
document.getElementById(arguments[0]).addEventListener('input', () => {
  const end = performance.now() + ms;
  while (performance.now() < end) { /* the page answers nothing meanwhile */ }
}, { once: true });
"""


def page_that_hangs(driver, keys, clipboard, pages, log):
    """A value typed into a page whose own code hangs on it. While the page still
    hangs, copy report block pressed in a tab of another site copies the block
    of that value, which says no answer came - and after the page woke up, what
    the field kept. What went wrong, one sentence each."""
    # Another site, so the browser runs it in another process, which answers.
    # Its tab is there before the page hangs, and the keyboard goes to it: a
    # command of ChromeDriver waits until the page answers again.
    hanging = driver.current_window_handle
    if len(driver.window_handles) != 1:
        raise NotMeasured("%d tabs are open before the page hangs, not one" % len(driver.window_handles))
    driver.switch_to.new_window("tab")
    other = driver.current_window_handle
    try:
        driver.get(pages[1])
        driver.switch_to.window(hanging)
        driver.get(pages[0])
        driver.execute_script("focusOn(arguments[0])", FIELD_ID)
        driver.execute_script(HANG_ON_INPUT, FIELD_ID, HANGS_SECONDS * 1000)
        time.sleep(SETTLE)
        press(keys, "next-value")
        pressed = time.monotonic()
        time.sleep(SETTLE)
        xdo("key", "--clearmodifiers", "ctrl+Tab")
        time.sleep(max(0.0, pressed + EXTENSION_WAITS_SECONDS + SETTLE - time.monotonic()))
        clipboard.put("nkb before the block of a silent page")
        press(keys, "copy-report")
        wait_for(lambda: clipboard.read().startswith("Value:"), True, 3.0)
        block, copied = clipboard.read(), time.monotonic() - pressed
        log("the page hangs, and %.1f s after the press the clipboard opens with %r"
            % (copied, block.split("\n", 1)[0]))
        if copied > HANGS_SECONDS:
            raise NotMeasured("the block was copied %.1f s after the press, when the page no longer hung" % copied)
        problems = block_problems(block, {
            "Delivery:": re.compile(r"Delivery: .* no answer from the page confirms it$"),
            "Kept:": re.compile(r"Kept: +not known - the page gave no answer after the value was sent"),
            "Page said:": "Page said: not known - the page gave no answer",
            "Target:": re.compile("Target: .*%s.* the page did not say which field$" % re.escape(pages[0])),
        }, log)
        time.sleep(max(0.0, pressed + HANGS_SECONDS + 2 * SETTLE - time.monotonic()))
        clipboard.put("nkb after the page woke up")
        press(keys, "copy-report")
        wait_for(lambda: clipboard.read().startswith("Value:"), True)
        problems += block_problems(clipboard.read(), {"Kept:": "Kept:      the whole value"}, log)
    finally:
        # Also after a failure, or every later check finds two tabs open.
        try:
            driver.switch_to.window(other)
            driver.close()
        finally:
            driver.switch_to.window(hanging)
    return problems


# What the panel keeps of the value that went out last, read from the storage
# of the extension's own page.
KEPT_SESSION = """
const done = arguments[arguments.length - 1];
chrome.storage.session.get('session').then((kept) => done(kept.session ?? ''), (e) => done('ERR ' + e));
"""

# What the panel's note says of a page read half a second after the value went in.
PAUSED_NOTE = re.compile(r"Checked after a pause\..*read 0\.\d s after the value went in")


def panel_answered_later(driver, keys, clipboard, panel, log):
    """In Chrome: a value typed into a field the page checks after a pause in
    the typing. Half a second after it went in the panel keeps what the page
    said, and the panel's Copy of the report block - the page asked again -
    copies the block with it. The page stays open in its tab meanwhile, and the
    panel opens in another. What went wrong, one sentence each."""
    driver.execute_script("focusOn('paused')")
    press(keys, "next-value")
    log("%s in the field checked after a pause: %r"
        % (keys["next-value"], until(lambda: field_value(driver, "paused"))))
    time.sleep(2 * SETTLE)
    page_tab = driver.current_window_handle
    driver.switch_to.new_window("tab")
    problems = []
    try:
        driver.get(panel)
        kept = driver.execute_async_script(KEPT_SESSION)
        found = PAUSED_NOTE.search(kept)
        log("the panel keeps %r" % (found.group(0) if found else None))
        if not found:
            problems.append("half a second after the value went in the panel keeps no note of the "
                            "page's answer: %r" % kept[-400:])
        clipboard.put("nkb before the panel's copy")
        until(lambda: driver.execute_script(
            "const fold = document.querySelector('[data-does=\"fold-report\"]');"
            "if (!document.querySelector('[data-does=\"copy-report\"]')) fold?.click();"
            "return Boolean(document.querySelector('[data-does=\"copy-report\"]'))"))
        # Clicked the way a person clicks, through the driver: a click by
        # script in a tab whose window does not hold the focus is refused the
        # clipboard ("Document is not focused", Chrome 150 and 158, measured
        # 2026-12-14), and whether the window holds it here is chance.
        driver.find_element("css selector", '[data-does="copy-report"]').click()
        wait_for(lambda: clipboard.read().startswith("Value:"), True)
        problems += block_problems(clipboard.read(),
                                   {"Page said:": page_said_line("Checked after a pause.")}, log)
    finally:
        driver.close()
        driver.switch_to.window(page_tab)
    return problems


# Which value a Copy button of the panel copies. The button of the next value
# carries its reference, and the band of the value sent last shows it, once
# unfolded, on the first of its lines.
COPIED_VALUE = {
    "copy-next": "return document.querySelector('[data-does=\"copy-next\"]')?.dataset.value ?? ''",
    "copy-last": (
        "const band = () => document.querySelector('[data-does=\"copy-last\"]')?.closest('.band');"
        "const shown = () => band()?.querySelector('.small.mono')?.textContent;"
        "if (band() && !shown()) band().querySelector('[data-does=\"fold-last\"]')?.click();"
        "return shown() ?? ''"),
}


def panel_copies(driver, clipboard, pack, panel, log):
    """In Chrome: the panel's two Copy buttons of a value, the next one and the
    one sent last, each put on the clipboard the text of the value the panel
    names, read from the pack file by Python, not by the extension. Before
    each click the clipboard holds a text of the test's own, so a click that
    copies nothing is seen. What went wrong, one sentence each."""
    texts = {"%s/%s" % (pack["id"], value): text for value, text in zip(pack["ids"], pack["values"])}
    page_tab = driver.current_window_handle
    driver.switch_to.new_window("tab")
    problems = []
    try:
        driver.get(panel)
        for does, reads in COPIED_VALUE.items():
            selector = '[data-does="%s"]' % does
            named = until(lambda: driver.execute_script(reads))
            wanted = texts.get(named)
            if wanted is None:
                problems.append("%s names %r, not one of the first values of %s"
                                % (does, named, pack["id"]))
                continue
            clipboard.put("nkb before " + does)
            # Clicked through the driver, as panel_answered_later says why.
            driver.find_element("css selector", selector).click()
            got = wait_for(clipboard.read, wanted)
            log("%s (%s): the clipboard holds %r" % (does, named, got))
            if got != wanted:
                problems.append("%s of %s left the clipboard holding %r, not the value %r"
                                % (does, named, got, wanted))
    finally:
        driver.close()
        driver.switch_to.window(page_tab)
    return problems


# The browser refuses the panel its list of shortcuts, and the panel draws again
# as it does when it comes back into view.
BREAK_DRAWING = ("chrome.commands.getAll = () => Promise.reject(new Error(arguments[0]));"
                 " document.dispatchEvent(new Event('visibilitychange'));")


def panel_that_cannot_draw(driver, panel, log):
    """In Chrome: a panel that cannot be drawn says why, instead of standing
    as it stood before. What went wrong, one sentence each."""
    page_tab = driver.current_window_handle
    driver.switch_to.new_window("tab")
    reason = "nkb: the browser said no"
    try:
        driver.get(panel)
        until(lambda: driver.execute_script(
            "return document.querySelector('[data-does=\"about-open\"]') !== null"))
        driver.execute_script(BREAK_DRAWING, reason)
        said = wait_for(lambda: reason in driver.execute_script("return document.body.innerText"), True)
        log("a panel that cannot be drawn says why: %s" % said)
    finally:
        driver.close()
        driver.switch_to.window(page_tab)
    return [] if said else ["a panel that could not be drawn did not say so"]


def repository():
    """The page GitHub at the panel's foot opens: the repository the workspace
    manifest names, read here by Python, not by the module."""
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    return manifest["workspace"]["package"]["repository"]


# Where the panel's dialog is, by its name, and where its keyboard is.
DIALOG = "return document.querySelector('[role=\"dialog\"]')?.getAttribute('aria-label') ?? ''"
KEYBOARD_ON = ("return document.querySelector('[role=\"dialog\"]') ? ''"
               " : document.activeElement?.dataset?.does ?? 'none'")


def click_at_foot(driver, selector):
    """Clicks a link at the panel's foot the way a person reaches it: the panel
    scrolled to its end, where the link stands above the said lines. The
    driver alone scrolls it only to the bottom edge, under those lines, which
    stay at the bottom of the panel."""
    found = driver.find_element("css selector", selector)
    driver.execute_script("arguments[0].scrollIntoView({block: 'center'})", found)
    found.click()


def panel_links(driver, panel, log):
    """In Chrome: the links at the panel's foot. About opens the program's
    About window over the panel, Esc closes it and the keyboard is back on the
    link, and GitHub opens a tab of its own at the project's repository - a
    browser without the network shows its error page there, at the same
    address or its own. What went wrong, one sentence each."""
    from selenium.webdriver.common.keys import Keys

    page_tab = driver.current_window_handle
    driver.switch_to.new_window("tab")
    panel_tab = driver.current_window_handle
    opened = []
    problems = []
    try:
        driver.get(panel)
        about = '[data-does="about-open"]'
        until(lambda: driver.execute_script("return Boolean(document.querySelector(arguments[0]))", about))
        click_at_foot(driver, about)
        heading = until(lambda: driver.execute_script(DIALOG))
        log("About at the panel's foot opens %r" % heading)
        if heading != "About Naughty Keyboard":
            problems.append("About at the panel's foot opened %r, not the About window" % heading)
        driver.switch_to.active_element.send_keys(Keys.ESCAPE)
        back = until(lambda: driver.execute_script(KEYBOARD_ON))
        log("Esc closes it, the keyboard on %r" % back)
        if back != "about-open":
            problems.append("Esc in the About window left the keyboard on %r, not on its link" % back)
        before = set(driver.window_handles)
        click_at_foot(driver, '[data-does="open-page"][data-value="source"]')
        opened = until(lambda: sorted(set(driver.window_handles) - before))
        if not opened:
            problems.append("GitHub at the panel's foot opened no tab")
        else:
            driver.switch_to.window(opened[0])
            address = until(lambda: "" if driver.current_url == "about:blank" else driver.current_url)
            log("GitHub opens a tab at %r" % address)
            wanted = repository()
            if address.startswith("http") and not address.startswith(wanted):
                problems.append("GitHub at the panel's foot opened %r, not %r" % (address, wanted))
    finally:
        for handle in opened + [panel_tab]:
            driver.switch_to.window(handle)
            driver.close()
        driver.switch_to.window(page_tab)
    return problems


# The Tools window: the code points its list shows, the verdict of a comparison, what
# the boxes hold and which of them has the keyboard.
TOOLS = """
const all = (selector) => [...document.querySelectorAll(selector)].map((made) => made.textContent);
return {
  title: document.querySelector('.finder header .title')?.textContent ?? '',
  points: all('.character .mono.small'),
  names: all('.character:not(.heading) .said'),
  verdict: document.querySelector('.tools-body .pill')?.textContent ?? '',
  boxes: all('.query.box .held'),
  keyboard: document.activeElement?.dataset?.value ?? '',
  note: document.querySelector('.finder .status .said')?.textContent ?? '',
  risks: all('.boxed .risk'),
};
"""
# What the test pastes, and the code points and one name it must come to.
PASTED = "a" + chr(13) + chr(10) + chr(0x200B) + chr(0x301)
PASTED_POINTS = ["U+0061", "U+000D", "U+000A", "U+200B", "U+0301"]
PASTED_NAME = "ZERO WIDTH SPACE"
# What a box shows in place of a space.
SPACE = chr(0x2423)
# As many code points as a box holds, and how long the panel may take to compare two of them and
# draw them: past that the tester sees a panel that does not answer.
FULL_BOX = 65536
MOST_SECONDS = 3.0


def tools_opened(driver, panel):
    """The panel with its Tools window open, from the link at its foot."""
    driver.get(panel)
    bring_to_front("Naughty Keyboard")
    link = '[data-does="tools-open"]'
    until(lambda: driver.execute_script("return Boolean(document.querySelector(arguments[0]))", link))
    click_at_foot(driver, link)
    return until(lambda: driver.execute_script(TOOLS)["title"])


def text_tools(driver, clipboard, panel, log):
    """In Chrome: the Tools window, with pastes from the system's clipboard. What went
    wrong, one sentence each."""
    page_tab = driver.current_window_handle
    driver.switch_to.new_window("tab")
    panel_tab = driver.current_window_handle
    problems = []

    def read(name, wanted):
        wait_for(lambda: driver.execute_script(TOOLS)[name], wanted)
        return driver.execute_script(TOOLS)

    def expect(what, got, wanted):
        log("%s: %r" % (what, got))
        if got != wanted:
            problems.append("%s: %r, not %r" % (what, got, wanted))

    try:
        expect("Tools at the panel's foot opens", tools_opened(driver, panel), "Tools")
        expect("the keyboard is in the box", driver.execute_script(TOOLS)["keyboard"], "text")
        clipboard.put(PASTED)
        xdo("key", "ctrl+v")
        seen = read("points", PASTED_POINTS)
        expect("a paste is listed as it was copied", seen["points"], PASTED_POINTS)
        if PASTED_NAME not in seen["names"]:
            problems.append("the list names no %s: %r" % (PASTED_NAME, seen["names"]))
        xdo("type", "x")
        expect("a key types after it", read("points", PASTED_POINTS + ["U+0078"])["points"],
               PASTED_POINTS + ["U+0078"])
        driver.find_element("css selector", '[data-does="tools-tool"][data-value="1"]').click()
        clipboard.put("same")
        xdo("key", "ctrl+v")
        read("boxes", ["same", ""])
        driver.find_element("css selector", '.query.box[data-value="second"]').click()
        clipboard.put("same ")
        xdo("key", "ctrl+v")
        expect("two texts that differ in a space at the end",
               read("verdict", "white space at the ends")["verdict"], "white space at the ends")
        xdo("key", "Escape")
        back = wait_for(lambda: driver.execute_script(KEYBOARD_ON), "tools-open")
        expect("Esc closes it, the keyboard on", driver.execute_script(KEYBOARD_ON) if not back else back,
               "tools-open")
        xdo("key", "Return")
        expect("opened again it holds the texts", read("boxes", ["same", "same" + SPACE])["boxes"],
               ["same", "same" + SPACE])
        # The most work there is: two full boxes with nothing in common.
        for at, letters in enumerate(("0123456789abcdef", "ghijklmnopqrstuv")):
            driver.find_element("css selector", '[data-does="tools-clear"][data-value="%d"]' % at).click()
            wait_for(lambda: driver.execute_script(TOOLS)["boxes"][at], "")
            clipboard.put(letters * (FULL_BOX // len(letters)))
            started = time.monotonic()
            xdo("key", "ctrl+v")
            held = until(lambda: driver.execute_script(TOOLS)["boxes"][at], 20)
            took = time.monotonic() - started
            log("full box %d, compared: drawn in %.1f s" % (at + 1, took))
            if not held or took > MOST_SECONDS:
                problems.append("a full box %d took %.1f s to draw and holds %r" % (at + 1, took, held[:20]))
        clipboard.put("one more")
        xdo("key", "ctrl+v")
        note = until(lambda: driver.execute_script(TOOLS)["note"])
        log("a paste into a full box: %r" % note)
        if "The box is full" not in note:
            problems.append("a paste into a full box said %r" % note)
    finally:
        driver.switch_to.window(panel_tab)
        driver.close()
        driver.switch_to.window(page_tab)
    return problems


def packs_stepped(driver, keys, first, second, log):
    """Next pack and previous pack, pressed on the second page. Each opens its
    pack from the first value, so the press after it types that value: the
    second pack's after a step forward, and the first pack's from its start
    after a step back, though the walk left that pack further on. What went
    wrong, one sentence each."""
    problems = []
    for action, pack in (("next-pack", second), ("previous-pack", first)):
        before = field_value(driver, FIELD_ID)
        press(keys, action)
        time.sleep(SETTLE)
        if field_value(driver, FIELD_ID) != before:
            problems.append("%s typed into the field" % keys[action])
        driver.execute_script("empty(arguments[0])", FIELD_ID)
        press(keys, "next-value")
        wanted = pack["values"][0]
        got = wait_value(driver, FIELD_ID, wanted)
        time.sleep(SETTLE)
        log("%s, then %s: the field holds %r" % (keys[action], keys["next-value"], got))
        if got != wanted:
            problems.append("after %s the field holds %r, not %r, the first value of %s"
                            % (keys[action], got, wanted, pack["id"]))
    return problems


# ---- the panel ------------------------------------------------------------------------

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


# The page of shortcuts of a browser built on Chromium: Edge shows its own
# pages under its own name.
SHORTCUTS_PAGE = ("chrome://extensions/shortcuts", "edge://extensions/shortcuts")


def opens_shortcuts_page(driver):
    """The panel's button under the list opens the browser's page of shortcuts in
    a tab of its own, or the sentence that says what it did instead."""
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


# Where a picture of the panel after the presses goes, beside the pictures of
# the gallery (panel_render.py): `chrome-live-after-presses.png`.
LIVE_PANELS = ROOT / "target" / "tmp" / "extension-render"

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


# What "Find a value" shows: whether it is open, where the keyboard is, what
# the query line holds, and the selected row's name and the pack beside it.
FINDER = """
const finder = document.querySelector('.finder');
const row = document.querySelector('.pick.selected');
const name = row?.querySelector('.name');
const aside = row ? [...row.querySelectorAll('.small.muted')].pop() : null;
return {
  open: Boolean(finder),
  focused: document.activeElement?.className ?? '',
  query: document.querySelector('.query .typed')?.textContent ?? null,
  name: name ? name.textContent : '',
  aside: aside ? aside.textContent : '',
  title: document.querySelector('header .title')?.textContent ?? '',
  recent: document.querySelector('.pick[data-kind="fold"] .name')?.textContent ?? '',
};
"""
# The fold of the recent values after one choice in the window (D106).
RECENT_AFTER_ONE = "Recent (1)"

# The query typed into "Find a value", which finds values of more than one pack.
QUERY = "bom"
# The names of the values it finds that a press types: a byte-order mark,
# however the pack spells it.
BOM_NAMES = re.compile(r"byte.order mark", re.IGNORECASE)


def values_named(name):
    """The built-in values called `name`, as (pack name, value) pairs."""
    found = []
    for pack_id in built_in():
        pack = read_pack(pack_id)
        found += [(pack["pack"]["name"], value.get("value")) for value in pack["values"]
                  if value.get("name") == name]
    return found


def firefox_sidebar(driver):
    """Firefox's sidebar as its own window reports it: open or not, the panel
    it shows, and where the window's keyboard is."""
    with driver.context(driver.CONTEXT_CHROME):
        return driver.execute_script("""
          const sidebar = window.SidebarController ?? window.SidebarUI;
          const focused = Services.focus.focusedElement;
          return JSON.stringify({
            open: sidebar?.isOpen ?? null,
            shows: sidebar?.currentID ?? null,
            focused: focused ? focused.localName + '#' + (focused.id || '') : null,
            window: Services.focus.focusedWindow?.location?.href ?? null,
          });""")


# The middle of the query line of "Find a value" in Firefox's sidebar, on the
# screen: found in the accessibility tree of the browser's own window, which
# holds the extension's page, because geckodriver opens no page of an
# extension. The line is the one element of the window with the role of a
# combo box, and Firefox calls it an editable one.
FIREFOX_QUERY_LINE = """
const done = arguments[arguments.length - 1];
const service = Cc['@mozilla.org/accessibilityService;1'].getService(Ci.nsIAccessibilityService);
const roles = [Ci.nsIAccessibleRole.ROLE_EDITCOMBOBOX, Ci.nsIAccessibleRole.ROLE_COMBOBOX];
const sidebar = document.getElementById('sidebar');
const start = Date.now();
function find(accessible, depth) {
  if (!accessible || depth > 60) return null;
  if (roles.includes(accessible.role)) return accessible;
  let child = accessible.firstChild;
  while (child) {
    const found = find(child, depth + 1);
    if (found) return found;
    child = child.nextSibling;
  }
  return null;
}
(function look() {
  const line = find(sidebar.contentDocument && service.getAccessibleFor(sidebar.contentDocument), 0);
  if (line) {
    const x = {}, y = {}, w = {}, h = {};
    line.getBounds(x, y, w, h);
    done([x.value + Math.floor(w.value / 2), y.value + Math.floor(h.value / 2)]);
  } else if (Date.now() - start > 8000) {
    done(null);
  } else {
    setTimeout(look, 200);
  }
})();
"""


def firefox_query_line(driver):
    """A point on the screen in the middle of the query line of "Find a value"
    in Firefox's sidebar: where the panel tells the tester to click. A click
    elsewhere in the panel does not give it the keyboard in Firefox 153
    (measured 2026-12-14), as it does in Firefox 161."""
    with driver.context(driver.CONTEXT_CHROME):
        point = driver.execute_async_script(FIREFOX_QUERY_LINE)
    if point is None:
        raise NotMeasured("the query line of Find a value is not in Firefox's accessibility tree")
    return point


def values_matching(names):
    """The built-in values whose name `names` finds."""
    found = []
    for pack_id in built_in():
        found += [value.get("value") for value in read_pack(pack_id)["values"]
                  if names.search(value.get("name", ""))]
    return found


def value_found(driver, panel, page, keys, log):
    """"Find a value" in the panel, typed into on the keyboard: the pack's name
    opens it with the keyboard on its query line, Escape closes it, and a query
    typed there and Enter make the selected value - of another pack - the one
    the next press in the page types. What went wrong, one sentence each,
    and the value chosen, or None."""
    from selenium.webdriver.common.by import By

    driver.get(panel)
    bring_to_front("Naughty Keyboard")
    until(lambda: driver.find_elements(By.CSS_SELECTOR, ".opener"))
    driver.find_element(By.CSS_SELECTOR, ".opener").click()
    shown = wait_for(lambda: driver.execute_script(FINDER)["focused"], "query")
    if shown != "query":
        return ["the pack's name opened no query line with the keyboard: %r"
                % driver.execute_script(FINDER)], None
    xdo("key", "Escape")
    still_open = wait_for(lambda: driver.execute_script(FINDER)["open"], False)
    focus = driver.execute_script(FINDER)["focused"]
    log("Escape: the window is %s, the keyboard on %r" % ("open" if still_open else "closed", focus))
    problems = []
    if still_open or "opener" not in focus:
        problems.append("Escape left the window %s and the keyboard on %r, not on the pack's name"
                        % ("open" if still_open else "closed", focus))
    driver.find_element(By.CSS_SELECTOR, ".opener").click()
    wait_for(lambda: driver.execute_script(FINDER)["focused"], "query")
    xdo("type", "--delay", "80", QUERY)
    typed = wait_for(lambda: driver.execute_script(FINDER)["query"], QUERY)
    chosen = driver.execute_script(FINDER)
    log("typed %r: the query line holds %r, %r selected in %r"
        % (QUERY, typed, chosen["name"], chosen["aside"]))
    if typed != QUERY:
        return problems + ["the query line holds %r after typing %r" % (typed, QUERY)], None
    named = values_named(chosen["name"])
    if len(named) != 1 or not chosen["aside"].startswith(named[0][0]):
        return problems + ["the selected row %r in %r is not one value of the packs: %r"
                           % (chosen["name"], chosen["aside"], named)], None
    pack_name, wanted = named[0]
    xdo("key", "Return")
    after = wait_for(lambda: driver.execute_script(FINDER)["title"], pack_name)
    if after != pack_name or driver.execute_script(FINDER)["open"]:
        problems.append("after Enter the panel is headed %r, not %r, and the window is %s"
                        % (after, pack_name, "open" if driver.execute_script(FINDER)["open"] else "closed"))
    # The value chosen is kept as recent: the window opened again folds it
    # above the packs.
    driver.find_element(By.CSS_SELECTOR, ".opener").click()
    recent = wait_for(lambda: driver.execute_script(FINDER)["recent"], RECENT_AFTER_ONE)
    log("the window opened again folds %r" % recent)
    if recent != RECENT_AFTER_ONE:
        problems.append("after the choice the window folds %r above the packs, not %r"
                        % (recent, RECENT_AFTER_ONE))
    xdo("key", "Escape")
    driver.get(page)
    bring_to_front(TITLE)
    driver.find_element("id", FIELD_ID).click()
    driver.execute_script("empty(arguments[0])", FIELD_ID)
    press(keys, "next-value")
    got = wait_value(driver, FIELD_ID, wanted)
    time.sleep(SETTLE)
    log("Enter, then %s in the page: the field holds %r" % (keys["next-value"], got))
    if got != wanted:
        problems.append("after choosing %r the field holds %r, not %r" % (chosen["name"], got, wanted))
    return problems, wanted


def found_by_shortcut(driver, page, keys, wanted, log, look=None, click=None):
    """The shortcut of "Find a value", pressed with the caret in a page's field,
    opens the side panel on the window, and the query typed on the keyboard
    after it and Enter choose there: the page's field is left alone, and the
    next press types the value chosen - one of `wanted`, the values the
    query can choose where the window cannot be read. What went wrong, one
    sentence each.

    `click` gives a point of the screen in the window, clicked before typing,
    for a browser that shows the window and leaves the keyboard in the page -
    Firefox always (161 measured 2026-12-07, 153 2026-12-14), and Chrome 158
    when its panel is open already, measured 2026-12-08 - and `look` what the
    browser says of its panel, logged after the shortcut and after the click."""
    driver.get(page)
    bring_to_front(TITLE)
    driver.find_element("id", FIELD_ID).click()
    driver.execute_script("empty(arguments[0])", FIELD_ID)
    press(keys, "open-packs")
    time.sleep(PANEL_READY)
    if look:
        log("after %s: %s" % (keys["open-packs"], look()))
    if click:
        where = click()
        xdo("mousemove", str(where[0]), str(where[1]), "click", "1")
        time.sleep(0.5)
        log("a click at %r: %s" % (where, look() if look else ""))
    xdo("type", "--delay", "80", QUERY)
    xdo("key", "Return")
    time.sleep(SETTLE)
    left = field_value(driver, FIELD_ID)
    log("%s, %r and Enter: the page's field holds %r" % (keys["open-packs"], QUERY, left))
    problems = []
    if left != "":
        problems.append("the keys typed after %s went into the page's field: %r"
                        % (keys["open-packs"], left))
    driver.find_element("id", FIELD_ID).click()
    driver.execute_script("empty(arguments[0])", FIELD_ID)
    press(keys, "next-value")
    wait_for(lambda: field_value(driver, FIELD_ID) in wanted, True)
    time.sleep(SETTLE)
    got = field_value(driver, FIELD_ID)
    log("then %s: the field holds %r" % (keys["next-value"], got))
    if got not in wanted:
        problems.append("after %s, %r and Enter the next press typed %r, not one of %r"
                        % (keys["open-packs"], QUERY, got, wanted))
    return problems


# A value of a length limit as the window names it: the count of a filler.
FILLED = re.compile(r"(\d+) x (\S)")


def filler(opened):
    """The value of a length limit that the row it starts from names."""
    filled = FILLED.fullmatch(opened["start"])
    return filled.group(2) * int(filled.group(1)) if filled else None


# The fields of the page that declare a rule (page.html): the id, what the row
# of the generator calls the rule - `maxlength` counts UTF-16 code units, and a
# number field without a step takes whole numbers - the lines and the choices
# the window it opens starts with, and what the value the walk starts from is,
# read off its row.
DECLARED = (
    ("five", "Length limit: at most 5 UTF-16 units", ["5", ""], ["UTF-16 units", "Any text"], filler),
    ("ten", "Number range: 1 to 10 in steps of 1", ["1", "10", "1"], ["Dot, 1.5"],
     lambda opened: opened["detail"]),
)

# What the panel shows of "Find a value" and of the generator window: the rows
# of the generators, the lines and the options in effect, the value the walk
# starts from and what has the keyboard.
GENERATING = """
const named = (row) => row?.querySelector('.name')?.textContent ?? '';
const texts = (selector) => [...document.querySelectorAll(selector)].map((one) => one.textContent);
const start = document.querySelector('.generator-list .pick.selected');
return {
  rows: [...document.querySelectorAll('.pick[data-kind="generator"]')].map(named),
  lines: texts('.query.form-line .typed'),
  options: texts('[data-does="generator-option"][aria-checked="true"]'),
  start: named(start),
  detail: start?.querySelector('.detail')?.textContent ?? '',
  keyboard: document.activeElement?.dataset?.does === 'generator-option'
    ? document.activeElement.textContent : '',
  title: document.querySelector('header .title')?.textContent ?? '',
};
"""


def rule_by_shortcut(driver, panel, page, keys, declared, log):
    """The shortcut of "Find a value", pressed in a field that `declared` a
    rule, read in a tab of the panel beside the page's tab - which hears the
    request as Chrome's side panel does: the row of the generator offers the
    field's rule, the window it opens starts on it, and the value the walk
    starts from is the one the next press types. What went wrong, one
    sentence each."""
    from selenium.webdriver.common.action_chains import ActionChains
    from selenium.webdriver.common.by import By
    from selenium.webdriver.common.keys import Keys

    field, row, lines, options, value_of = declared

    def shown():
        return driver.execute_script(GENERATING)

    def pressed(*presses):
        ActionChains(driver).send_keys(*presses).perform()

    driver.get(page)
    page_tab = driver.current_window_handle
    driver.switch_to.new_window("tab")
    driver.get(panel)
    panel_tab = driver.current_window_handle
    until(lambda: driver.find_elements(By.CSS_SELECTOR, ".opener"))
    driver.switch_to.window(page_tab)
    bring_to_front(TITLE)
    driver.find_element("id", field).click()
    press(keys, "open-packs")
    time.sleep(PANEL_READY)
    driver.switch_to.window(panel_tab)
    offered = wait_for(lambda: row in shown()["rows"], True)
    rows = shown()["rows"]
    log("%s in the field %r: the generators read %r" % (keys["open-packs"], field, rows))
    if not offered:
        return ["after %s in the field %r the generators read %r, and none is %r"
                % (keys["open-packs"], field, rows, row)]
    driver.find_elements(By.CSS_SELECTOR, '.pick[data-kind="generator"]')[rows.index(row)].click()
    wait_for(lambda: shown()["lines"], lines)
    opened = shown()
    log("the row opens the window: %r with %r, starting at %r"
        % (opened["lines"], opened["options"], opened["start"]))
    if opened["lines"] != lines or opened["options"] != options:
        return ["the row %r opened the window at %r with %r, not %r with %r"
                % (row, opened["lines"], opened["options"], lines, options)]
    problems = []
    if len(lines) == 3:
        # The keyboard is in the first line: the choice stands after the third.
        walked = []
        for presses in ((Keys.TAB,) * 3, (Keys.ARROW_RIGHT,), (Keys.ARROW_LEFT,)):
            pressed(*presses)
            time.sleep(SETTLE)
            walked.append(shown()["keyboard"])
        log("Tab to the choice, the right arrow, the left arrow: the keyboard is on %r" % walked)
        if walked != ["Dot, 1.5", "Comma, 1,5", "Dot, 1.5"]:
            problems.append("Tab, the right and the left arrow had the keyboard on %r" % walked)

    def moved():
        now = shown()
        return now if now["start"] != opened["start"] else None

    pressed(Keys.ARROW_DOWN)
    started = until(moved)
    wanted = value_of(started) if started else None
    if not wanted:
        return [*problems, "the down arrow moved the start to %r, not a value to type" % started]
    pressed(Keys.ENTER)
    closed = wait_for(lambda: shown()["lines"], [])
    title = shown()["title"]
    log("down and Enter: starts at %r, the window %s, the panel headed %r"
        % (started["start"], "closed" if closed == [] else "open", title))
    if closed != [] or row not in title:
        problems.append("after Enter the window is %s and the panel headed %r, not %r"
                        % ("closed" if closed == [] else "open", title, row))
    driver.close()
    driver.switch_to.window(page_tab)
    bring_to_front(TITLE)
    driver.find_element("id", FIELD_ID).click()
    driver.execute_script("empty(arguments[0])", FIELD_ID)
    press(keys, "next-value")
    got = wait_value(driver, FIELD_ID, wanted)
    log("then %s: the field holds %r" % (keys["next-value"], got))
    if got != wanted:
        problems.append("after the values of %r were used the next press typed %r, not %r (%s)"
                        % (row, got, wanted, started["start"]))
    return problems


# ---- the pack folder -------------------------------------------------------------------

# The folder a tester imports: a pack of their own, padded with comment lines to
# about a mebibyte so a press measures the cost of carrying the copy, one that
# takes the place of the built-in `whitespace` and does not load, a file that is
# no pack, and a pack in a folder inside it, which is not read.
IMPORTED_NAME = "Imported names"
CANARY_NAME = "Imported canary"
CANARY = "nkb imported 42"
PADDING_LINES = 10_500
# What the window says of the folder once it is imported: two pack files, one
# of them in place of a built-in pack.
IMPORTED_STATE = "packs: 2 \N{MIDDLE DOT} used instead of another pack: 1"

# The row of "Find a value" that opens the pack folder window.
OWN_PACKS_ROW = '.pick[data-kind="own-packs"]'

# What the panel shows of the pack folder window.
FOLDER = """
const shown = document.querySelector('.finder[role="dialog"]');
const all = (selector) => [...(shown?.querySelectorAll(selector) ?? [])].map((made) => made.textContent);
return {
  heading: shown?.querySelector('header .title')?.textContent ?? '',
  said: all('.said'),
  small: all('.small'),
  reports: all('.report'),
  forget: Boolean(shown?.querySelector('[data-does="folder-forget"]')),
};
"""


def team_folder(where):
    """The folder `team-packs` under `where`, written for the test."""
    folder = where / "team-packs"
    (folder / "old").mkdir(parents=True)
    text = (ROOT / "packs" / "whitespace.toml").read_text(encoding="utf-8")
    for old, new in (('id          = "whitespace"', 'id          = "imported-names"'),
                     ('name        = "Whitespace"', 'name        = "%s"' % IMPORTED_NAME),
                     ('name   = "Trailing space"', 'name   = "%s"' % CANARY_NAME)):
        if old not in text:
            raise NotMeasured("packs/whitespace.toml no longer holds %r" % old)
        text = text.replace(old, new, 1)
    text = re.sub(r"(?m)^value  = .*$", 'value  = "%s"' % CANARY, text, count=1)
    text += "".join("# padding %05d %s\n" % (at, "x" * 80) for at in range(PADDING_LINES))
    (folder / "imported-names.toml").write_text(text, encoding="utf-8", newline="")
    (folder / "whitespace.toml").write_text('format = 1\n\n[pack]\nid = "whitespace"\n',
                                            encoding="utf-8", newline="")
    (folder / "notes.txt").write_text("not a pack\n", encoding="utf-8", newline="")
    (folder / "old" / "imported-old.toml").write_text(text.replace("imported-names", "imported-old"),
                                                      encoding="utf-8", newline="")
    return folder


def folder_window(driver, panel, way='[data-does="folder-open"]'):
    """The panel with the pack folder window open: from the pack's name, "Find
    a value" and `way` - the button in its head, or `OWN_PACKS_ROW`."""
    from selenium.webdriver.common.by import By

    driver.get(panel)
    bring_to_front("Naughty Keyboard")
    until(lambda: driver.find_elements(By.CSS_SELECTOR, ".opener"))
    driver.find_element(By.CSS_SELECTOR, ".opener").click()
    until(lambda: driver.find_elements(By.CSS_SELECTOR, way))
    driver.find_element(By.CSS_SELECTOR, way).click()
    return wait_for(lambda: driver.execute_script(FOLDER)["heading"], "Pack folder")


def timed_press(driver, keys):
    """Seconds from the press of the next value to a value in the empty field,
    and the value."""
    started = time.monotonic()
    press(keys, "next-value")
    wait_for(lambda: field_value(driver, FIELD_ID) != "", True)
    took = time.monotonic() - started
    got = field_value(driver, FIELD_ID)
    time.sleep(SETTLE)
    return took, got


def folder_imported(driver, panel, page, keys, log):
    """The tester's own folder of packs, in Chrome: the pack folder window opens
    from the row above the packs in "Find a value", the folder picked for its Import button is
    read - its pack files only, not the folder inside it - with what `nkb lint`
    says of the pack that does not load, a value of the imported pack found in
    "Find a value" is the one the next press in a page types, the copy costs
    a press little, and Forget takes the packs away again. What went wrong, one
    sentence each.

    The folder goes into the picker the way ChromeDriver uploads one, with
    Chrome's own dialogs kept shut: what the tester sees of them is measured
    by hand."""
    from selenium.webdriver.common.by import By

    where = Path(tempfile.mkdtemp(prefix="nkb-ext-folder-"))
    problems = []
    try:
        folder = team_folder(where)
        driver.get(page)
        bring_to_front(TITLE)
        driver.find_element("id", FIELD_ID).click()
        driver.execute_script("empty(arguments[0])", FIELD_ID)
        before = field_value(driver, FIELD_ID)
        took, got = timed_press(driver, keys)
        log("a press before the import: %.2f s to type %r" % (took, got))
        if folder_window(driver, panel, OWN_PACKS_ROW) != "Pack folder":
            return ["the row of Find a value opened no pack folder window: %r"
                    % driver.execute_script(FOLDER)]
        driver.execute_cdp_cmd("Page.setInterceptFileChooserDialog", {"enabled": True})
        driver.find_element(By.CSS_SELECTOR, '[data-does="folder-import"]').click()
        picker = until(lambda: driver.find_elements(By.CSS_SELECTOR, "input[type=file]"))
        if not picker:
            return ["the Import button made no picker of a folder"]
        picker[0].send_keys(str(folder))
        shown = wait_for(lambda: IMPORTED_STATE in " ".join(driver.execute_script(FOLDER)["small"]), True)
        window = driver.execute_script(FOLDER)
        log("imported: %r" % {key: value for key, value in window.items() if key != "reports"})
        if not shown:
            return ["after the import the window says %r, not %r" % (window, IMPORTED_STATE)]
        reports = "\n".join(window["reports"])
        log("nkb lint in the window: %r" % reports[:200])
        if "whitespace, does not load" not in window["said"] or "team-packs/whitespace.toml" not in reports \
                or "E003" not in reports:
            problems.append("the window does not say why whitespace does not load: %r" % window)
        if not window["forget"]:
            problems.append("the window offers no Forget once a folder is imported")
        # A value of the imported pack, chosen in "Find a value".
        xdo("key", "Escape")
        driver.get(panel)
        bring_to_front("Naughty Keyboard")
        until(lambda: driver.find_elements(By.CSS_SELECTOR, ".opener"))
        driver.find_element(By.CSS_SELECTOR, ".opener").click()
        wait_for(lambda: driver.execute_script(FINDER)["focused"], "query")
        xdo("type", "--delay", "40", CANARY_NAME)
        selected = wait_for(lambda: driver.execute_script(FINDER)["name"], CANARY_NAME)
        if selected != CANARY_NAME:
            return problems + ["Find a value selects %r for %r, not the imported value"
                               % (selected, CANARY_NAME)]
        xdo("key", "Return")
        title = wait_for(lambda: driver.execute_script(FINDER)["title"], IMPORTED_NAME)
        log("Enter on %r: the panel is headed %r" % (CANARY_NAME, title))
        if title != IMPORTED_NAME:
            problems.append("after choosing the imported value the panel is headed %r" % title)
        # The press in a page the copy has not reached yet, then the next.
        driver.get(page)
        bring_to_front(TITLE)
        driver.find_element("id", FIELD_ID).click()
        driver.execute_script("empty(arguments[0])", FIELD_ID)
        took, got = timed_press(driver, keys)
        log("the first press in a fresh page: %.2f s to type %r" % (took, got))
        if got != CANARY:
            problems.append("the press after choosing the imported value typed %r, not %r" % (got, CANARY))
        driver.execute_script("empty(arguments[0])", FIELD_ID)
        press(keys, "back-one-value")
        time.sleep(SETTLE)
        took, got = timed_press(driver, keys)
        log("back one, then a press in the same page: %.2f s to type %r" % (took, got))
        # Forget takes the packs away, and the pack in use with them.
        folder_window(driver, panel)
        driver.find_element(By.CSS_SELECTOR, '[data-does="folder-forget"]').click()
        gone = wait_for(lambda: driver.execute_script(FOLDER)["forget"], False)
        window = driver.execute_script(FOLDER)
        log("forgotten: %r" % window["said"])
        if gone or not any("forgotten" in said for said in window["said"]):
            problems.append("Forget left the window saying %r" % window)
        xdo("key", "Escape")
        driver.get(panel)
        said = wait_for(lambda: driver.execute_script(
            "return [...document.querySelectorAll('.status .said')].map((made) => made.textContent)"
            ".join(' ')").find("imported-names") >= 0, True)
        log("the panel after Forget says the pack is gone: %s" % said)
        if not said:
            problems.append("after Forget the panel does not say the imported pack is gone")
        if before != "":
            problems.append("the field held %r before the presses" % before)
    finally:
        try:
            driver.execute_cdp_cmd("Page.setInterceptFileChooserDialog", {"enabled": False})
        except Exception:  # noqa: BLE001 - the browser may be gone, and the run says why
            pass
        shutil.rmtree(where, ignore_errors=True)
    return problems


def side_panels(driver):
    """How many side panels of the extension Chrome holds open: the targets of
    its developer protocol that show the panel's page. A tab is not one of them
    while the test shows the page with the field."""
    found = driver.execute_cdp_cmd("Target.getTargets", {})["targetInfos"]
    return len([target for target in found if target.get("url", "").endswith("/panel.html")])


# How far above the window's bottom edge the test clicks in Chrome's side
# panel: in the foot of "Find a value", where its hints stand.
PANEL_FOOT = 24


def chrome_panel_foot(driver):
    """A point of the screen in the foot of Chrome's side panel. The panel
    stands right of the page and reaches the window's bottom edge (Chrome 158,
    measured 2026-12-08), and Chrome's driver does not list it, so the test
    cannot ask the panel itself where it stands."""
    window = driver.get_window_rect()
    page = driver.execute_script("return window.innerWidth")
    return (window["x"] + (page + window["width"]) // 2, window["y"] + window["height"] - PANEL_FOOT)


# A panel tells the background it is open once its script runs, a moment after
# Chrome shows it: a second press before that opens it again (panel.js).
PANEL_READY = 1.5


def panel_toggles(driver, keys, log):
    """The same shortcut opens the side panel and closes it again: what went
    wrong, one sentence each."""
    problems = []
    for wanted in (1, 0):
        press(keys, "toggle-visibility")
        got = wait_for(lambda: side_panels(driver), wanted)
        log("%s: %d side panel open" % (keys["toggle-visibility"], got))
        if got != wanted:
            problems.append("after %s Chrome holds %d side panels open, not %d"
                            % (keys["toggle-visibility"], got, wanted))
        time.sleep(PANEL_READY)
    return problems


def form_checked(driver, pages, keys, is_open, reads, clipboard, log):
    """The check of a whole form, from a side panel opened anew: `is_open` says
    whether one is open, and `reads` reads it. What went wrong, one sentence
    each."""
    # The shortcut that opens the panel lets the extension into the page in
    # front, and going on to another origin takes that back.
    driver.get(pages[0])
    bring_to_front(TITLE)
    for _ in range(1 + is_open()):
        press(keys, "toggle-visibility")
        time.sleep(PANEL_READY)
    if not is_open():
        raise NotMeasured("%s opened no side panel" % keys["toggle-visibility"])
    panel = reads(driver)
    try:
        return whole_form(driver, pages[1].replace("/page.html", "/form.html"), keys, panel, clipboard, log)
    finally:
        panel.close()


# ---- the runs -------------------------------------------------------------------------

def run_chrome(folder, pages, packs, clipboard, log):
    run_chromium("Chrome", chrome, folder, pages, packs, clipboard, log)


def run_edge(folder, pages, packs, clipboard, log):
    run_chromium("Edge", edge, folder, pages, packs, clipboard, log)


def run_chromium(name, start, folder, pages, packs, clipboard, log):
    """The whole run in a browser built on Chromium, `name` started by `start`."""
    pack, second = packs
    profile = tempfile.mkdtemp(prefix="nkb-ext-%s-" % name.lower())
    try:
        driver = start(folder, profile, ["--host-resolver-rules=MAP %s 127.0.0.1" % INSECURE_HOST])
    except NotMeasured:
        shutil.rmtree(profile, ignore_errors=True)
        raise
    try:
        log("%s %s" % (name, driver.capabilities.get("browserVersion", "?")))
        info = chrome_extension(driver)
        if info["errors"] or info["warnings"]:
            raise Red("%s reports %r %r" % (name, info["errors"], info["warnings"]))
        given = ["%s=%s" % (k, v) for k, v in sorted(info["commands"]) if v]
        log("assigned by %s from the manifest: %s" % (name, ", ".join(given) or "none"))
        keys = chrome_keys(driver, info)
        panel = "chrome-extension://%s/panel.html" % info["id"]
        rows = panel_rows(driver, panel)
        problems = panel_problems(driver, rows)
        # The module draws the panel: the pack the first press types from.
        heading = panel_heading(driver, panel, [pack["name"], "0 / %d" % pack["total"]])
        log("panel before the presses: %r" % heading)
        if heading[0] != pack["name"]:
            problems.append("the panel is headed %r, not the first pack %r" % (heading, pack["name"]))
        if problems:
            raise Red("\n  ".join(problems))
        first_page(driver, pages[0], keys, pack["values"], log)
        problems = second_page(driver, pages[1], keys, pack["values"], log)
        problems += report_copied(driver, keys, clipboard, pack, pages[1], log)
        problems += panel_copies(driver, clipboard, pack, panel, log)
        problems += panel_links(driver, panel, log)
        problems += text_tools(driver, clipboard, panel, log)
        problems += panel_that_cannot_draw(driver, panel, log)
        problems += packs_stepped(driver, keys, pack, second, log)
        problems += panel_toggles(driver, keys, log)
        # The walk ended on the first value: the panel reads what the
        # background kept of the presses in the pages. "Find a value" comes
        # after it, since its choice moves the tester to another pack.
        counter = "1 / %d" % pack["total"]
        heading = panel_heading(driver, panel, [pack["name"], counter])
        log("panel after the presses: %r" % heading)
        if heading[1] != counter:
            problems.append("after the walk the panel counts %r, not %r" % (heading[1], counter))
        if problems:
            raise Red("\n  ".join(problems))
        # The panel the presses left, to look at: its bands come from the
        # module, with the words of the browser.
        driver.execute_script("document.querySelector('[data-does=\"fold-report\"]')?.click()")
        until(lambda: driver.execute_script("return Boolean(document.querySelector('pre.report'))"))
        picture = LIVE_PANELS / ("%s-live-after-presses.png" % name.lower())
        picture.parent.mkdir(parents=True, exist_ok=True)
        driver.save_screenshot(str(picture))
        log("the panel after the presses: %s" % picture)
        problems, wanted = value_found(driver, panel, pages[1], keys, log)
        if wanted is not None:
            problems += found_by_shortcut(driver, pages[1], keys, [wanted], log)
            # Again, with the side panel the first press opened still open:
            # Chrome shows the window there and leaves the keyboard in the
            # page, and the window says to click it.
            log("side panels open: %d" % side_panels(driver))
            problems += found_by_shortcut(driver, pages[1], keys, [wanted], log,
                                          click=lambda: chrome_panel_foot(driver))
        for declared in DECLARED:
            problems += rule_by_shortcut(driver, panel, pages[1], keys, declared, log)
        problems += page_answered_later(driver, keys, clipboard, pages[0], log)
        problems += panel_answered_later(driver, keys, clipboard, panel, log)
        problems += page_that_hangs(driver, keys, clipboard, pages, log)
        problems += folder_imported(driver, panel, pages[1], keys, log)
        problems += form_checked(driver, pages, keys, lambda: side_panels(driver) > 0, ChromePanel,
                                 clipboard, log)
        if problems:
            raise Red("\n  ".join(problems))
    finally:
        driver.quit()
        shutil.rmtree(profile, ignore_errors=True)


def run_firefox(folder, pages, packs, clipboard, log):
    pack, second = packs
    work = tempfile.mkdtemp(prefix="nkb-ext-firefox-")
    try:
        driver, addon = firefox(folder, work, {"network.dns.localDomains": INSECURE_HOST},
                                system_access=True)
        try:
            log("Firefox %s" % driver.capabilities.get("browserVersion", "?"))
            keys = firefox_keys(driver, addon)
            # The panel is not opened here: geckodriver refuses to navigate to a
            # page of an extension ("not allowed in this context", Firefox 161).
            first_page(driver, pages[0], keys, pack["values"], log)
            problems = second_page(driver, pages[1], keys, pack["values"], log)
            problems += report_copied(driver, keys, clipboard, pack, pages[1], log)
            problems += packs_stepped(driver, keys, pack, second, log)
            # Its sidebar cannot be read either: the press after the choice
            # types one of the values the query names, never the next value
            # of the pack in use.
            problems += found_by_shortcut(driver, pages[1], keys, values_matching(BOM_NAMES), log,
                                          lambda: firefox_sidebar(driver),
                                          lambda: firefox_query_line(driver))
            problems += page_answered_later(driver, keys, clipboard, pages[0], log)
            problems += page_that_hangs(driver, keys, clipboard, pages, log)
            problems += form_checked(driver, pages, keys,
                                     lambda: json.loads(firefox_sidebar(driver))["open"] is True,
                                     FirefoxPanel, clipboard, log)
            if problems:
                raise Red("\n  ".join(problems))
        finally:
            driver.quit()
    finally:
        shutil.rmtree(work, ignore_errors=True)


RUNS = {"chrome": run_chrome, "firefox": run_firefox, "edge": run_edge}
# The folder build.py wrote that each browser loads: Edge takes Chrome's, as
# the Edge Add-ons store does.
FOLDERS = {"edge": "chrome"}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--browsers", default="chrome,firefox")
    parser.add_argument("--extension", type=Path, default=ROOT / "target" / "extension",
                        help="the folder build.py wrote (default: target/extension)")
    args = parser.parse_args(argv)
    if not sys.platform.startswith("linux"):
        print("NOT MEASURED: this test needs Linux, with Xvfb, openbox, xdotool and xclip")
        return 2
    packs = (expected(), expected(1))
    processes = start_screen()
    server = serve()
    port = server.server_address[1]
    pages = ["http://127.0.0.1:%d/page.html" % port, "http://%s:%d/page.html" % (INSECURE_HOST, port)]
    clipboard = Clipboard()
    verdict = 0
    try:
        check_clipboard(clipboard)
        for browser in args.browsers.split(","):
            def log(line, browser=browser):
                print("%s: %s" % (browser, line), flush=True)
            try:
                RUNS[browser](args.extension / FOLDERS.get(browser, browser), pages, packs, clipboard, log)
                log("PASS")
            except Red as red:
                log("FAIL: %s" % red)
                verdict = max(verdict, 1)
            except NotMeasured as why:
                log("NOT MEASURED: %s" % why)
                verdict = 2
    except NotMeasured as why:
        print("NOT MEASURED: %s" % why)
        verdict = 2
    finally:
        clipboard.close()
        server.shutdown()
        stop(processes)
    return verdict


if __name__ == "__main__":
    sys.exit(main())
