"""The field adapter on pages of every kind it meets, in Chrome and in Firefox.

    python extension/tests/fields.py [--browsers chrome,firefox] [--extension DIR] [--show]

Opens fields.html in each browser without a screen and runs the adapter of the
built extension (field.js, with the module) the way a press runs it, once a
case: a field with the focus and its cursor where the case puts it, a value
typed through the adapter's field - in place of all it holds, or at the cursor
- and what the field holds after, read by the page, not by the adapter, beside
what the module says it kept. The extension itself is not loaded: its scripts run in the
page's world here, and browser.py presses the real shortcut on a few of these
fields. `--show` prints every answer, for a case whose answer is being measured.

What it requires is the table CASES, for each browser. Two controls run first,
and without them the run means nothing (exit code 2):

- A: text typed by the driver reaches a field of the page at all.
- B: each case starts from the text it put in the field, so what the field
  holds after comes from the adapter.

Needs `pip install -r extension/tests/requirements.txt`. The browsers come from
Selenium Manager, as in browser.py.
"""

import argparse
import http.server
import json
import shutil
import sys
import tempfile
import threading
from pathlib import Path
from urllib.parse import urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from kit import ROOT, NotMeasured, Red, downloaded, started  # noqa: E402

PAGE_FILES = ("fields.html", "fields-page.js")
BUILT_FILES = ("field.js", "nkb_web.js", "nkb_web_bg.wasm")
# The pages name their encoding themselves, in their first lines.
TYPES = {".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm"}
FRAME = b"<!doctype html><title>other</title><input>"

KOWALSKI = "Kowalski "
EMOJI = "ab\U0001F600c"
THUMB = "ab\U0001F44D\U0001F3FD"
TYPED = "nkb control 123"
# Stands for the origin of the frame of another origin, whose port is the
# run's.
OTHER_ORIGIN = "the origin of the other frame"


class Case:
    """A field, the text the adapter types, the text the field held before,
    how the text goes in - in place of it all, or at the cursor `at` - and what
    each browser must answer."""

    def __init__(self, field, text, old="old", expect=None, chrome=None, firefox=None,
                 way="replace", at=None):
        self.field = field
        self.text = text
        self.old = old
        self.way = way
        self.at = at
        self.expect = dict(expect or {})
        self.by_browser = {"chrome": chrome or {}, "firefox": firefox or {}}

    def expected(self, browser):
        return {**self.expect, **self.by_browser[browser]}


def typed(holds, verdict="identical"):
    return {"heard": True, "verdict": verdict, "holds": holds}


def named(label, ident, tag="input", name="", transform="none"):
    """What names a field: what the adapter reads before the value goes in."""
    return {"label": label, "id": ident, "tag": tag, "name": name, "transform": transform}


def said(invalid="no", error="", described=""):
    """What the page says of the field as the value goes in, as the module reads
    it: its error message only where it marks the field invalid."""
    return {"said": {"invalid": invalid, "error": error, "described": described}}


def cut(holds, verdict, kept_utf16, inside_grapheme=False, splits_pair=False):
    return {**typed(holds, verdict), "kept_utf16": kept_utf16,
            "inside_grapheme": inside_grapheme, "splits_pair": splits_pair}


# The answers measured in Chrome 158 and Firefox 161 on 2026-12-02, the same in
# both but where a case says otherwise.
CASES = [
    Case("text", KOWALSKI, expect={**typed(KOWALSKI), **named("Text", "text")}),
    # A field of one line: each line break a space, those at the end gone.
    Case("text", "one\ntwo", expect=typed("one two", "line-breaks-as-spaces")),
    Case("text", "one\r\ntwo\r\n", expect=typed("one two", "line-breaks-as-spaces")),
    Case("text", "\none\n\ntwo\n\n", expect=typed(" one  two", "line-breaks-as-spaces")),
    Case("text", "one\rtwo\u2028three",
         expect=typed("one two\u2028three", "line-breaks-as-spaces")),
    Case("area", "one\ntwo",
         expect={**typed("one\ntwo"), **named("Area", "area", tag="textarea")}),
    # A limit keeps a pair whole and may break a cluster.
    Case("five", KOWALSKI, expect=cut("Kowal", "cut-at-limit", 5)),
    Case("three", EMOJI, expect=cut("ab", "cut-at-limit", 2)),
    Case("four", THUMB, expect=cut("ab\U0001F44D", "cut-at-limit", 4, inside_grapheme=True)),
    Case("area-three", EMOJI, expect=cut("ab", "cut-at-limit", 2)),
    # Code of the page that slices by units splits a pair.
    Case("slices", EMOJI, expect=cut("ab\ud83d", "cut", 3, inside_grapheme=True,
                                     splits_pair=True)),
    Case("number", KOWALSKI, old="12", expect=typed("", "empty")),
    Case("date", "2027-03-28", old="", expect={**typed("2027-03-28"), "set": True}),
    Case("date", KOWALSKI, old="", expect={**typed("", "empty"), "set": True}),
    Case("email", " a\b.example ", expect=typed("a\b.example", "white-space-at-ends")),
    # The value of a password field is never read: the page counts the reads.
    # Its description is.
    Case("password", KOWALSKI,
         expect={"heard": True, "verdict": "unread", "reads": 0, "holds": KOWALSKI,
                 "declared": {"minlength": "12", "autocomplete": "new-password"},
                 **said(described="At least 12 characters.")},
         chrome={"failed": [], "message": ""},
         firefox={"failed": ["tooShort"]}),
    Case("pattern", KOWALSKI,
         expect={**typed(KOWALSKI), "failed": ["patternMismatch"],
                 "declared": {"pattern": "[0-9]+", "required": ""}}),
    Case("read-only", KOWALSKI, old=None, expect={"refused": "read-only", "holds": "kept"}),
    Case("check", KOWALSKI, old=None, expect={"refused": "not-text", "holds": "false"}),
    Case("choice", KOWALSKI, old=None, expect={"refused": "not-text", "holds": "one"}),
    Case("nothing", KOWALSKI, old=None, expect={"refused": "no-field"}),
    # The page's code: no key reaches a filter on keys, a filter on input
    # takes out what it does not like, `beforeinput` cancelled stops nothing.
    Case("keys", KOWALSKI, expect=typed(KOWALSKI)),
    Case("digits", KOWALSKI, expect=typed("", "empty")),
    Case("refuses", KOWALSKI, expect=typed(KOWALSKI)),
    Case("upper", KOWALSKI, expect=typed("KOWALSKI ", "different")),
    # An editor keeps a space at the end as a no-break space, and the whole
    # editor is the field, wherever in it the focus is.
    Case("editable", KOWALSKI, old=None, expect=typed("Kowalski\u00a0", "same-after-nfkc")),
    Case("inner", KOWALSKI, old=None, expect=typed("Kowalski\u00a0", "same-after-nfkc")),
    Case("frame", KOWALSKI, expect=typed(KOWALSKI)),
    # A document in design mode: the body is the field. Selecting from its
    # root instead left the old text beside the new in Firefox 161.
    Case("design", KOWALSKI, old=None, expect=typed("design|Kowalski\u00a0", "same-after-nfkc")),
    Case("other", KOWALSKI, old=None,
         expect={"refused": "other-origin-frame", "detail": OTHER_ORIGIN}),
    Case("open-shadow", KOWALSKI, expect=typed(KOWALSKI)),
    Case("open-shadow-editor", KOWALSKI, old=None,
         expect=typed("Kowalski\u00a0", "same-after-nfkc")),
    # A closed shadow root is closed to the page's world: the content script
    # sees into it, and browser.py presses the shortcut there.
    Case("closed-shadow", KOWALSKI, expect={"refused": "no-field", "holds": "old"}),
    # What names a field: its label without the text of the fields inside it,
    # its aria-label, the elements its aria-labelledby points at - never
    # itself, never an editor - its placeholder, and the style of its letters.
    Case("labelled", KOWALSKI,
         expect={**typed(KOWALSKI), **named("Last name", "labelled", name="lastName")}),
    Case("aria-named", KOWALSKI, expect={**typed(KOWALSKI), **named("Search the site", "aria-named")}),
    Case("pointed", KOWALSKI, expect={**typed(KOWALSKI), **named("Card number for", "pointed")}),
    Case("placeheld", KOWALSKI, expect={**typed(KOWALSKI), **named("e.g. 00-950", "placeheld")}),
    Case("styled", KOWALSKI,
         expect={**typed(KOWALSKI), **named("Styled", "styled", transform="uppercase")}),
    Case("notes", KOWALSKI, old=None,
         expect={**typed("Kowalski\u00a0", "same-after-nfkc"), **named("Notes", "notes", tag="div")}),
    # A label of a megabyte is read to 200 characters, one behind a hundred
    # thousand elements not at all: the placeholder names the field.
    Case("huge-text", KOWALSKI, expect={**typed(KOWALSKI), **named("x" * 200, "huge-text")}),
    Case("many-children", KOWALSKI, expect={**typed(KOWALSKI), **named("many", "many-children")}),
    # What the page says as the value goes in. A description is read, and so is
    # the error message of a check on input, before the press returns. A check
    # after a pause or on leaving the field has said nothing yet. The error
    # message of a field not marked invalid is not read at all, as ARIA says. A
    # mark of its own kind is read as it is, and a description holding the
    # field without the text of any field in it.
    Case("hint", KOWALSKI, expect={**typed(KOWALSKI), **said(described="Between 2 and 40 letters.")}),
    Case("at-once", KOWALSKI, expect={**typed(KOWALSKI), **said("yes", "Use letters only.")}),
    Case("paused", KOWALSKI, expect={**typed(KOWALSKI), **said()}),
    Case("on-leave", KOWALSKI, expect={**typed(KOWALSKI), **said()}),
    Case("stale", KOWALSKI, expect={**typed(KOWALSKI), **said()}),
    Case("spelling", KOWALSKI, expect={**typed(KOWALSKI), **said("spelling")}),
    Case("card", KOWALSKI, expect={**typed(KOWALSKI), **said(described="Shown on the card")}),
    # At the cursor: the value goes in between the field's own text, and what
    # the field kept is said of the value alone.
    Case("text", "XY", old="ab", way="insert", at=1, expect=typed("aXYb")),
    Case("area", KOWALSKI, old="ab", way="insert", at=2, expect=typed("ab" + KOWALSKI)),
    # The field's own two units take their share of its limit of five.
    Case("five", KOWALSKI, old="ab", way="insert", at=2,
         expect=cut("abKow", "cut-at-limit", 3)),
    # What a password field held before is never read either.
    Case("password", KOWALSKI, old="ab", way="insert", at=1,
         expect={"heard": True, "verdict": "unread", "reads": 0, "holds": "a" + KOWALSKI + "b"},
         chrome={"failed": [], "message": ""},
         firefox={"failed": ["tooShort"]}),
]


# What the page says later of a field a value went into, read by the adapter
# (answerOf, the attributes as the page wrote them) `wait` milliseconds after
# the value went in, the focus gone from the field where `leave` says so: a
# check after a pause has answered by the time the background asks again, a
# check on leaving the field only once the focus left. A password field's
# value is still never read.
LATER = [
    ("paused", 0, False, {"invalid": "false", "error": ""}),
    ("paused", 500, False, {"invalid": "true", "error": "Use letters only."}),
    ("on-leave", 500, False, {"invalid": "false", "error": "", "described": ""}),
    ("on-leave", 0, True, {"invalid": "true", "error": "Use letters only.",
                           "described": "Use letters only."}),
    ("password", 0, True, {"invalid": "", "described": "At least 12 characters.", "reads": 0}),
]


def flat(answer):
    """The answer of one case with the module's outcome and its verdict at the top."""
    outcome = answer["outcome"]
    found = {key: value for key, value in answer.items() if key != "outcome"}
    found.update(outcome)
    found.update(outcome.get("about", {}))
    found.update(outcome.get("judged", {}))
    kept = found.get("kept")
    if isinstance(kept, dict):
        found["kept_utf16"] = kept["utf16_units"]
    return found


# ---- the page -------------------------------------------------------------------------

def serve(built):
    files = {name: HERE / name for name in PAGE_FILES}
    files.update({name: built / name for name in BUILT_FILES})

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


# ---- the browsers ---------------------------------------------------------------------

def chrome(work):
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


def firefox(work):
    from selenium import webdriver
    from selenium.webdriver.firefox.service import Service

    options = webdriver.FirefoxOptions()
    downloaded(options)
    options.add_argument("-headless")
    log = Path(work) / "geckodriver.log"
    return started(lambda: webdriver.Firefox(options=options, service=Service(log_output=str(log))),
                   log)


STARTS = {"chrome": chrome, "firefox": firefox}


# ---- the cases ------------------------------------------------------------------------

def undo_after_typing(driver):
    """Ctrl+Z after the adapter typed into a field gives back what it held."""
    from selenium.webdriver.common.action_chains import ActionChains
    from selenium.webdriver.common.keys import Keys

    driver.execute_script("return run('text', arguments[0], 'old')", KOWALSKI)
    ActionChains(driver).key_down(Keys.CONTROL).send_keys("z").key_up(Keys.CONTROL).perform()
    return driver.execute_script("return holdsOf('text')")


def run_cases(browser, driver, page, show, log):
    other_origin = "http://localhost:%d" % urlsplit(page).port
    driver.get(page)
    ready = driver.execute_async_script(
        "const done = arguments[arguments.length - 1];"
        "ready().then(() => done(true), (error) => done(String(error)));")
    if ready is not True:
        raise NotMeasured("the page did not get ready: %s" % ready)
    # Control A: keys reach a field of the page.
    driver.find_element("id", "control").send_keys(TYPED)
    got = driver.execute_script("return document.getElementById('control').value")
    if got != TYPED:
        raise NotMeasured("control A: typed %r, the field holds %r" % (TYPED, got))

    problems = []
    for case in CASES:
        answer = flat(json.loads(driver.execute_script(
            "return run(...arguments)", case.field, case.text, case.old, case.way, case.at)))
        # Control B: the case starts from its own text.
        if case.old is not None and answer["before"] != case.old:
            raise NotMeasured("control B: %s held %r before the adapter, not %r"
                              % (case.field, answer["before"], case.old))
        name = "%s %r%s" % (case.field, case.text, " at %s" % case.at if case.way == "insert" else "")
        if show:
            log("%s -> %s" % (name, json.dumps(answer, ensure_ascii=True, sort_keys=True)))
        if answer.get("beside") != "beside the editor":
            problems.append("%s: the text beside the editor became %r" % (name, answer.get("beside")))
        for key, wanted in case.expected(browser).items():
            wanted = other_origin if wanted == OTHER_ORIGIN else wanted
            if answer.get(key) != wanted:
                problems.append("%s: %s is %r, not %r" % (name, key, answer.get(key), wanted))

    for field, wait, leave, wanted in LATER:
        found = json.loads(driver.execute_async_script(
            "const done = arguments[arguments.length - 1];"
            "later(arguments[0], arguments[1], arguments[2], arguments[3]).then(done,"
            " (error) => done(JSON.stringify({error: String(error)})));",
            field, KOWALSKI, wait, leave))
        name = "%s later %d ms%s" % (field, wait, " after leaving" if leave else "")
        if show:
            log("%s -> %s" % (name, json.dumps(found, ensure_ascii=True, sort_keys=True)))
        for key, value in wanted.items():
            if found.get(key) != value:
                problems.append("%s: %s is %r, not %r" % (name, key, found.get(key), value))

    after_undo = undo_after_typing(driver)
    if show:
        log("undo -> %r" % after_undo)
    if after_undo != "old":
        problems.append("one undo after the adapter typed gives %r, not 'old'" % after_undo)
    if problems:
        raise Red("\n  ".join(problems))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--browsers", default="chrome,firefox")
    parser.add_argument("--extension", type=Path, default=ROOT / "target" / "extension" / "chrome",
                        help="a folder build.py wrote (default: target/extension/chrome)")
    parser.add_argument("--show", action="store_true", help="print every answer")
    args = parser.parse_args(argv)
    server = serve(args.extension)
    page = "http://127.0.0.1:%d/fields.html" % server.server_address[1]
    verdict = 0
    try:
        for browser in args.browsers.split(","):
            def log(line, browser=browser):
                print("%s: %s" % (browser, line), flush=True)
            work = tempfile.mkdtemp(prefix="nkb-ext-fields-")
            try:
                driver = STARTS[browser](work)
                try:
                    log("%s %s" % (browser, driver.capabilities.get("browserVersion", "?")))
                    run_cases(browser, driver, page, args.show, log)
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
    return verdict


if __name__ == "__main__":
    sys.exit(main())
