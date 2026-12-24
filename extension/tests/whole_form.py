"""The check of a whole form, clicked in the side panel the way a tester clicks it.

A part of browser.py, which opens the browsers, gives the shortcuts their keys and
calls `whole_form` in each.

The form adapter runs on its own in forms.py. What only a real panel can show is
here: a page that does not hold the keyboard, because the click in the panel took
it, the background between the two, and a page the browser has not let the
extension into yet. No driver lists the side panel, so each browser is asked for it
in its own way - Chrome through its developer protocol, Firefox through the
accessibility tree of its window - and the clicks are the mouse's.
"""

import json
import time
import urllib.request

from kit import NotMeasured, bring_to_front, until, wait_for, xdo

TITLE = "nkb-extension-test form"
CHECK = "Check the form"
NEXT = "Next values"
PUT_BACK = "Put back"
# The fields of form.html a value goes into, in the page's order.
FIELDS = ("name", "city", "email", "items", "password", "note")
CHECKED = "Fields checked: %d" % len(FIELDS)

# How long a check of the form may take: each field in turn, and half a second
# before all are read once more.
CHECK_SECONDS = 20.0
# How long the page hangs on the value typed into it: past the time the
# extension waits for a page (PAGE_WAIT_MS in background.js).
HANGS_SECONDS = 9

HOLDS = """
return JSON.stringify([Object.fromEntries(arguments[0].map(
  (id) => [id, document.getElementById(id).value])), submits]);
"""
HANG_ON_INPUT = """
const ms = arguments[1];
document.getElementById(arguments[0]).addEventListener('input', () => {
  const end = performance.now() + ms;
  while (performance.now() < end) { /* the page answers nothing meanwhile */ }
}, { once: true });
"""

# What the panel shows: its words, and the buttons by the name a screen reader
# gives them, each with where it stands in the panel.
CHROME_PANEL = """
JSON.stringify({
  text: document.body.innerText,
  keyboard: document.activeElement?.dataset?.does ?? "",
  buttons: [...document.querySelectorAll("button")].map((made) => {
    const at = made.getBoundingClientRect();
    return { name: made.getAttribute("aria-label") ?? made.textContent,
      off: made.disabled || made.getAttribute("aria-disabled") === "true",
      x: at.x + at.width / 2, y: at.y + at.height / 2 };
  }),
})
"""
# Where the panel's corner stands on the screen, which only an event of the
# mouse over it says.
CHROME_CORNER = """
globalThis.nkbCorner = null;
addEventListener("mousemove", (event) => {
  globalThis.nkbCorner = [event.screenX - event.clientX, event.screenY - event.clientY];
}, true);
"""
FIREFOX_PANEL = """
const service = Cc["@mozilla.org/accessibilityService;1"].getService(Ci.nsIAccessibilityService);
const { ROLE_PUSHBUTTON, ROLE_TEXT_LEAF } = Ci.nsIAccessibleRole;
const { STATE_UNAVAILABLE } = Ci.nsIAccessibleStates;
const words = [], buttons = [];
function read(accessible, depth) {
  if (!accessible || depth > 60) return;
  if (accessible.role === ROLE_TEXT_LEAF) words.push(accessible.name);
  if (accessible.role === ROLE_PUSHBUTTON) {
    const x = {}, y = {}, w = {}, h = {}, state = {}, more = {};
    accessible.getBounds(x, y, w, h);
    accessible.getState(state, more);
    buttons.push({ name: accessible.name, off: Boolean(state.value & STATE_UNAVAILABLE),
      x: x.value + w.value / 2, y: y.value + h.value / 2 });
  }
  for (let child = accessible.firstChild; child; child = child.nextSibling) read(child, depth + 1);
}
const shown = document.getElementById("sidebar")?.contentDocument;
if (shown) read(service.getAccessibleFor(shown), 0);
return JSON.stringify({ text: words.join("\\n"), buttons });
"""


class ChromePanel:
    """Chrome's side panel, asked through a line of the developer protocol of its own:
    the driver offers none to a page it does not list."""

    def __init__(self, driver):
        import websocket  # the client Selenium itself brings

        options = next(value for name, value in driver.capabilities.items()
                       if isinstance(value, dict) and "debuggerAddress" in value)
        with urllib.request.urlopen("http://%s/json/list" % options["debuggerAddress"], timeout=5) as answer:
            pages = json.load(answer)
        found = [page for page in pages if page["url"].endswith("/panel.html")]
        if len(found) != 1:
            raise NotMeasured("the browser lists %d side panels, not one" % len(found))
        self.line = websocket.create_connection(found[0]["webSocketDebuggerUrl"], timeout=10,
                                                suppress_origin=True)
        self.asked = 0
        self.ask(CHROME_CORNER)
        # The panel stands right of the page, over the window's lower part.
        window = driver.get_window_rect()
        x = window["x"] + window["width"] - self.ask("innerWidth") // 2
        y = window["y"] + window["height"] // 2
        xdo("mousemove", str(x), str(y), "mousemove", str(x + 1), str(y + 1))
        self.corner = until(lambda: self.ask("nkbCorner"))
        if self.corner is None:
            raise NotMeasured("the mouse at %r is not over the side panel" % ((x, y),))

    def ask(self, expression):
        self.asked += 1
        self.line.send(json.dumps({"id": self.asked, "method": "Runtime.evaluate",
                                   "params": {"expression": expression, "returnByValue": True}}))
        while True:
            answer = json.loads(self.line.recv())
            if answer.get("id") == self.asked:
                return answer["result"]["result"].get("value")

    def look(self):
        shown = json.loads(self.ask(CHROME_PANEL))
        for button in shown["buttons"]:
            button["x"] += self.corner[0]
            button["y"] += self.corner[1]
        return shown

    def close(self):
        self.line.close()


class FirefoxPanel:
    """Firefox's sidebar, as the accessibility tree of the browser's window has it."""

    def __init__(self, driver):
        self.driver = driver

    def look(self):
        with self.driver.context(self.driver.CONTEXT_CHROME):
            return json.loads(self.driver.execute_script(FIREFOX_PANEL))

    def close(self):
        """Nothing was opened to read it."""


def click(panel, name):
    """A click of the mouse on the panel's button `name`, once it can be used."""
    def ready():
        return next((one for one in panel.look()["buttons"] if one["name"] == name and not one["off"]), None)

    found = until(ready, 8.0)
    if found is None:
        raise NotMeasured("the panel has no button %r to click: %r" % (name, panel.look()))
    xdo("mousemove", str(round(found["x"])), str(round(found["y"])), "click", "1")


def says(panel, wanted, seconds=8.0):
    """Whether the panel comes to say `wanted`."""
    return wait_for(lambda: wanted in panel.look()["text"], True, seconds)


def whole_form(driver, page, keys, panel, clipboard, log):
    """The form of `page` checked from `panel`, a side panel open beside a page the
    browser has not let the extension into: first refused, then started by the
    shortcut the window asks for, copied, checked again with the next values, put
    back, and stopped by a page that hangs. What went wrong, one sentence each."""
    problems = []

    def expect(what, right, shown=None):
        log("form: %s: %s" % (what, "yes" if right else "NO"))
        if not right:
            problems.append("%s: no%s" % (what, "" if shown is None else ", but %r" % (shown,)))

    def said(what, wanted, seconds=8.0):
        right = says(panel, wanted, seconds)
        expect(what, right, None if right else panel.look()["text"])

    def holds():
        return json.loads(driver.execute_script(HOLDS, (*FIELDS, "outside")))

    driver.get(page)
    bring_to_front(TITLE)
    old, _ = holds()
    click(panel, CHECK)
    said("the window says what a check does", "Types one test value into every field")
    click(panel, CHECK)
    said("a page the extension was not let into is said to need a shortcut", keys["open-packs"])
    expect("nothing was typed there", holds() == [old, 0], holds())

    # Firefox's driver clicks into the page and leaves the keyboard on the button
    # just clicked in the panel, as a tester does who presses the shortcut at
    # once: its Space must not press that button as well.
    driver.find_element("id", "name").click()
    xdo("key", "--clearmodifiers", keys["open-packs"].lower())
    said("the shortcut starts the check", CHECKED, CHECK_SECONDS)
    first, submits = holds()
    expect("every field got a value", all(first[field] not in ("", old[field]) for field in FIELDS), first)
    expect("the field outside the form was left alone", first["outside"] == old["outside"], first["outside"])
    expect("the page submitted nothing", submits == 0, submits)
    for what, wanted in [
        ("the field with a limit is said to cut", "cut: 1"),
        ("the password is said to be unread", "not read: 1"),
        ("the box to tick is said to be left", "lists, tick boxes and options: 1"),
        ("the attempt to submit is said", "tried to submit the form, blocked: 1"),
        ("what the page said on leaving a field stands there", "Checked on leaving."),
    ]:
        said(what, wanted)

    clipboard.put("nkb before the ticket")
    click(panel, "Copy")
    head = "Form check: %s" % page
    wait_for(lambda: clipboard.read().startswith(head), True)
    ticket = clipboard.read()
    expect("Copy gives the ticket", ticket.startswith(head)
           and "Fields:     %d typed into" % len(FIELDS) in ticket, ticket)

    click(panel, NEXT)
    wait_for(lambda: holds()[0]["note"] not in (first["note"], old["note"]), True, CHECK_SECONDS)
    said("the next check comes to its end", CHECKED, CHECK_SECONDS)
    second, _ = holds()
    expect("it typed other values", all(second[field] != first[field] for field in ("name", "email", "note")),
           second)

    click(panel, PUT_BACK)
    said("putting back says how many fields", "Put back: %d." % (len(FIELDS) - 1))
    back, submits = holds()
    expect("each field but the password holds what it held", back == {**old, "password": back["password"]}, back)
    expect("still nothing was submitted", submits == 0, submits)

    driver.execute_script(HANG_ON_INPUT, "city", HANGS_SECONDS * 1000)
    started = time.monotonic()
    click(panel, NEXT)
    said("a page that hangs stops the check", "the page gave no answer after a value", CHECK_SECONDS)
    stopped = time.monotonic() - started
    log("form: the window said so after %.1f s" % stopped)
    if stopped >= HANGS_SECONDS:
        raise NotMeasured("the window said so after %.1f s, when the page no longer hung" % stopped)
    said("the field it hung on is counted", "no answer: 1")
    time.sleep(HANGS_SECONDS - stopped + 1)
    click(panel, PUT_BACK)
    said("the fields go back once the page wakes up", "Put back: ")
    back, submits = holds()
    expect("and hold what they held", back == {**old, "password": back["password"]}, back)
    expect("a form can be submitted again", driver.execute_script(
        "document.getElementById('order').requestSubmit(); return submits") == submits + 1)

    # The mouse leaves the keyboard on no button: Escape closes the window all
    # the same.
    click(panel, "Copy")
    xdo("mousemove_relative", "--", "-150", "0", "click", "1", "key", "Escape")
    said("Escape closes the window", "Every field of a form at once")
    keyboard = panel.look().get("keyboard")
    if keyboard is not None:
        expect("the keyboard is back on the button that opened it", keyboard == "form-open", keyboard)
    return problems
