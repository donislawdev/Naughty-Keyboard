"""The check of a whole form on pages of every kind it meets, in Chrome and in Firefox.

    python extension/tests/forms.py [--browsers chrome,firefox] [--extension DIR] [--show]

Opens forms.html in each browser without a screen and runs the form adapter of
the built extension (form.js and field.js, with the module) the way the
extension's script runs it: a form built, every field typed into, all of them
read once more, and what they held put back. The extension itself is not
loaded: its scripts run in the page's world here, and browser.py clicks the
real button of the panel. `--show` prints every answer.

A control runs first, and without it the run means nothing (exit code 2): text
typed by the driver reaches a field of the page at all, and each form starts
from the texts its page put in it.

Needs `pip install -r extension/tests/requirements.txt`.
"""

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from kit import NotMeasured, Red, run_pages  # noqa: E402

PAGE_FILES = ("forms.html", "forms-page.js")
BUILT_FILES = ("field.js", "form.js", "nkb_web.js", "nkb_web_bg.wasm")
TYPED = "nkb control 123"


def left_of(words):
    """The fields left alone, by the script's words: a reason and a count."""
    words = words.split()
    return dict(zip(words[::2], map(int, words[1::2]), strict=True))


def whole(answer, problems):
    """A form with a field of each kind."""
    [check] = answer["checks"]
    typed = ["name", "mail", "code", "count", "day", "notes", "secret", "long", "outside"]
    problems.same("whose fields", check["scope"], "form")
    problems.same("how many get a value", check["count"], len(typed))
    problems.same("left alone", left_of(check["left"]),
                  {"hidden": 2, "disabled": 1, "read-only": 1, "picked": 2, "file": 1,
                   "no-value": 1})
    for name, held in check["holds"].items():
        changed = held != answer["before"][name]
        problems.same("%s changed" % name, changed, name in typed)
    # The fields hear what they hear from a person, each of it once.
    visit = ["focus", "focusin", "input", "change", "blur", "focusout"]
    for name in ("mail", "code", "count", "notes", "secret", "outside"):
        problems.same("%s heard" % name, check["heard"][name], visit)
    problems.same("the field with the focus heard", check["heard"]["name"],
                  [*visit, "focus", "focusin"])
    problems.same("reads of the password", answer["reads"], 0)
    problems.same("put back", answer["back"], {"back": 8, "changed": 0, "gone": 0})
    wanted = {**answer["before"], "secret": check["holds"]["secret"]}
    problems.same("held after", answer["after"], wanted)
    problems.same("put back twice", answer["backAgain"], {"back": 0, "changed": 0, "gone": 0})


def sends(answer, problems):
    """A page that sends its form as the person types."""
    [check] = answer["checks"]
    problems.same("how often the page sent the form", answer["submits"], 0)
    problems.holds("the panel says it was stopped", check["said"], "submit")
    problems.same("put back", answer["back"], {"back": 3, "changed": 0, "gone": 0})
    problems.same("held after", answer["after"], answer["before"])


def editors(answer, problems):
    """An empty editor of a form gets a value, one with a text does not."""
    [check] = answer["checks"]
    problems.same("how many get a value", check["count"], 2)
    problems.same("left alone", left_of(check["left"]), {"editor": 1})
    problems.same("the letter", check["holds"]["written"], "a letter")
    problems.same("the empty editor changed", check["holds"]["empty"] != "", True)
    problems.same("put back", answer["back"], {"back": 2, "changed": 0, "gone": 0})
    problems.same("held after", {name: text.strip() for name, text in answer["after"].items()},
                  answer["before"])


def loose(answer, problems):
    """Fields of no form: those of the page, and no editor."""
    [check] = answer["checks"]
    problems.same("whose fields", check["scope"], "page")
    # The page's own control field stands above them.
    problems.same("how many get a value", check["count"], 3)
    problems.same("left alone", left_of(check["left"]), {"editor": 1})
    problems.same("held after", answer["after"], answer["before"])


def nested(answer, problems):
    """Fields in a shadow root and in a frame, all of one form."""
    [check] = answer["checks"]
    problems.same("whose fields", check["scope"], "form")
    problems.same("how many get a value", check["count"], 3)
    problems.same("left alone", left_of(check["left"]), {"frame": 1})
    problems.same("all changed", [name for name, text in check["holds"].items()
                                  if text == answer["before"][name]], [])
    problems.same("held after", answer["after"], answer["before"])


def moves(answer, problems):
    """A field gone when its turn comes, and one the page changes later."""
    [check] = answer["checks"]
    pills = [pill for _, pill in check["rows"]]
    problems.same("how many get a value", check["count"], 3)
    problems.same("the row of the field that is gone", pills[1], "not typed")
    problems.same("what the page put in later", check["holds"]["third"], "by the page")
    problems.same("the row of the field changed later", pills[2], "changed")
    problems.same("put back", answer["back"], {"back": 2, "changed": 0, "gone": 0})
    problems.same("held after", answer["after"], answer["before"])


def upper(answer, problems):
    """What a page changes as it arrives cannot be put back, and that is counted."""
    problems.same("put back", answer["back"], {"back": 2, "changed": 1, "gone": 0})
    problems.same("held after", answer["after"], {**answer["before"], "second": "SECOND"})


def many(answer, problems):
    """No more than a hundred fields in one check, and the rest counted."""
    [check] = answer["checks"]
    problems.same("how many get a value", check["count"], 100)
    problems.same("left alone", left_of(check["left"]), {"more": 30})
    problems.same("put back", answer["back"], {"back": 100, "changed": 0, "gone": 0})


def empty(answer, problems):
    """A form with nothing to type into."""
    [check] = answer["checks"]
    problems.same("how many get a value", check["count"], 0)
    problems.same("left alone", left_of(check["left"]), {"picked": 1})


def twice(answer, problems):
    """Two checks and one putting back: what was there before the first."""
    first, second = answer["checks"]
    for name in ("first", "second", "third"):
        problems.same("%s has another value" % name,
                      first["holds"][name] != second["holds"][name], True)
    problems.same("held after", answer["after"], answer["before"])


def typed_between(answer, problems):
    """The tester typed into a field between two checks: that text goes back."""
    problems.same("held after", answer["after"], {**answer["before"], "first": "by the tester"})


# The form of a case, how many checks run over it, what the tester types before
# the last one, and what is asked of the answer.
CASES = [
    ("whole", 1, None, whole),
    ("sends", 1, None, sends),
    ("editors", 1, None, editors),
    ("loose", 1, None, loose),
    ("nested", 1, None, nested),
    ("moves", 1, None, moves),
    ("upper", 1, None, upper),
    ("many", 1, None, many),
    ("empty", 1, None, empty),
    ("editors", 2, None, lambda answer, problems: problems.same(
        "held after", {name: text.strip() for name, text in answer["after"].items()},
        answer["before"])),
    ("moves", 2, None, lambda answer, problems: problems.same(
        "put back", answer["back"], {"back": 2, "changed": 0, "gone": 0})),
    ("sends", 2, None, twice),
    ("upper", 2, "by the tester", lambda answer, problems: problems.same(
        "the first field", answer["after"]["first"], "by the tester")),
    ("sends", 2, "by the tester", typed_between),
    # Started on a page that answered too late, so nothing was typed: the page
    # sends its form as ever.
    ("whole", 0, None, lambda answer, problems: problems.same(
        "held after", answer["after"], answer["before"])),
]


class Problems:
    """What one case did not meet, each with the case's name."""

    def __init__(self, case):
        self.case = case
        self.found = []

    def same(self, what, got, wanted):
        if got != wanted:
            self.found.append("%s: %s is %r, not %r" % (self.case, what, got, wanted))

    def holds(self, what, lines, part):
        if not any(part in line for line in lines):
            self.found.append("%s: %s: %r is in none of %r" % (self.case, what, part, lines))


def run_cases(browser, driver, page, show, log):
    driver.get(page)
    ready = driver.execute_async_script(
        "const done = arguments[arguments.length - 1];"
        "ready().then(() => done(true), (error) => done(String(error)));")
    if ready is not True:
        raise NotMeasured("the page did not get ready: %s" % ready)
    driver.find_element("id", "control").send_keys(TYPED)
    got = driver.execute_script("return document.getElementById('control').value")
    if got != TYPED:
        raise NotMeasured("control: typed %r, the field holds %r" % (TYPED, got))
    found = []
    for name, checks, typed, asked in CASES:
        case = "%s, %d check%s" % (name, checks, "" if checks == 1 else "s")
        answer = json.loads(driver.execute_async_script(
            "const done = arguments[arguments.length - 1];"
            "runForm(arguments[0], arguments[1], arguments[2]).then(done, (error) =>"
            " done(JSON.stringify({error: String(error), stack: String(error.stack)})));",
            name, checks, typed))
        if show:
            log("%s -> %s" % (case, json.dumps(answer, ensure_ascii=True, sort_keys=True)))
        if "error" in answer:
            found.append("%s: %s\n%s" % (case, answer["error"], answer["stack"]))
            continue
        problems = Problems(case)
        asked(answer, problems)
        problems.same("the focus came back", answer["focusBack"], True)
        problems.same("a field of no form of the page", answer["beside"], TYPED)
        if name not in ("nested", "many", "loose"):
            problems.same("the form is sent once the check is over", answer["sentAfter"], 1)
        found.extend(problems.found)
    if found:
        raise Red("\n  ".join(found))


def main(argv=None):
    return run_pages(__doc__, "forms.html", PAGE_FILES, BUILT_FILES, run_cases, argv)


if __name__ == "__main__":
    sys.exit(main())
