"""The tools of the website used in Chrome and in Firefox, without a screen.

    python web/tests/tools.py SITE [--browsers chrome,firefox] [--out DIR]

SITE is the folder Hugo wrote the whole site into. The test serves it from this
machine and uses every tool on its page, in English and in Polish, and more briefly
in every other language the site is built in:

- what each tool answers to its example and to a text typed into it;
- that the copied text is the one the page promised, read back by pasting it;
- that a pasted text keeps its line ends, and that a paste which put nothing in
  the box is not taken for the text typed after it;
- that the counter says of a text what the browser itself measures in it;
- that a page with a tool sends nothing: no request reaches the server while a
  text is typed and checked, and a script that tries to send one is refused by
  the browser. The same script on a page without a tool does reach the server,
  or the run is red, because a check that sees no request anywhere would call
  every page quiet;
- that on a phone the tool stands on the first screen and the page does not
  scroll sideways;
- that in every language the tool starts, answers in the words of that language,
  and the bar at the top of the page fits the window, whatever its words are;
- that no page of the site, with a tool or without one, scrolls sideways in the
  narrowest window the browser opens (320 px in Chrome, 500 in Firefox).

It saves a picture of every tool at both widths for a person to look at:
`target/tmp/site-tools/<browser>/`.

Exit 0 when every browser passed, 1 when one was red, 2 when one could not be
measured (its browser did not start).
"""

import argparse
import functools
import http.server
import re
import sys
import threading
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "extension" / "tests"))

from kit import NotMeasured, Red, headless, in_every_browser, wait_for  # noqa: E402  found by the path above

HIDDEN = {"en": "/tools/invisible-character-detector/", "pl": "/pl/narzedzia/niewidoczne-znaki-w-tekscie/"}
COMPARE = {"en": "/tools/compare-two-texts/", "pl": "/pl/narzedzia/porownaj-dwa-teksty/"}
LENGTH = {"en": "/guides/character-limit-test-text/", "pl": "/pl/poradniki/tekst-do-testu-limitu-znakow/"}
COUNT = {"en": "/tools/character-counter/", "pl": "/pl/narzedzia/licznik-znakow/"}
TOOLS = {"hidden": HIDDEN, "compare": COMPARE, "length": LENGTH, "count": COUNT}
NO_TOOL = "/tools/"

ZERO_WIDTH_SPACE = chr(0x200B)
NO_BREAK_SPACE = chr(0x00A0)
E_ACUTE = chr(0x00E9)
COMBINING_ACUTE = chr(0x0301)
FAMILY = chr(0x200D).join(map(chr, (0x1F468, 0x1F469, 0x1F467)))
TOKYO = chr(0x6771) + chr(0x4EAC)

PHONE = (375, 812)
DESKTOP = (1280, 900)
NARROWEST = (320, 812)
# The narrowest window with a row of links in the bar at the top (over 63rem), the narrowest with
# all of them (over 78rem), and the usual ones around them.
BAR_WIDTHS = (375, 700, 1009, 1024, 1249, 1280)

# Asks for an address from inside the page, as a script that wanted to send a text would.
SENDS = """
const done = arguments[arguments.length - 1];
fetch(arguments[0]).then(() => done("sent"), () => done("refused"));
"""

# A paste as the page hears of it: the event with the text, and then what the browser
# leaves in the box and tells about it. With no text in the box nothing is told. Chrome
# takes the text of a made-up paste from `clipboardData`, Firefox from the other two.
PASTES = """
const [text, left] = arguments;
const box = document.querySelector(".tool textarea");
const data = new DataTransfer();
data.setData("text/plain", text);
box.focus();
box.select();
const paste = { clipboardData: data, data: text, dataType: "text/plain", bubbles: true };
box.dispatchEvent(new ClipboardEvent("paste", paste));
if (left !== null) {
  box.value = left;
  box.dispatchEvent(new InputEvent("input", { inputType: "insertFromPaste", bubbles: true }));
}
"""

LOOK = """
const tool = document.querySelector(".tool").getBoundingClientRect();
return { top: tool.top + scrollY, wide: document.documentElement.scrollWidth, view: innerWidth };
"""


# What of the bar at the top does not fit: a part outside the window, words broken into
# two lines, or two neighbours one over the other.
BAR = """
const bar = document.querySelector(".site-header .container");
const parts = [...bar.querySelectorAll(":scope > *, .nav > a")].filter((one) => one.checkVisibility());
const wrong = [];
for (const one of parts) {
  const { left, right, height } = one.getBoundingClientRect();
  const name = one.textContent.trim().split(/\\s+/).slice(0, 3).join(" ");
  if (left < 0 || right > innerWidth) wrong.push(`${name}: outside the window`);
  const line = parseFloat(getComputedStyle(one).lineHeight) || 24;
  if (one.matches("a") && one.getClientRects().length && height > 2 * line) wrong.push(`${name}: in two lines`);
}
const row = [...bar.children].filter((one) => one.checkVisibility()).map((one) => one.getBoundingClientRect());
row.sort((one, other) => one.left - other.left);
row.forEach((one, at) => {
  if (at && one.left < row[at - 1].right - 1) wrong.push("two parts stand one over the other");
});
return wrong;
"""


WIDER = "return document.documentElement.scrollWidth - document.documentElement.clientWidth"

# How much of the counter's table is out of its frame, where a phone hides it.
CUT = """
const frame = document.querySelector(".tool-units").parentElement;
return frame.scrollWidth - frame.clientWidth;
"""

# How the browser itself measures the text in the box: a field's `maxlength` looks at the first
# number, and a request carries as many bytes as the second.
MEASURED = """
const { value } = document.querySelector(".tool textarea");
return [value.length, new TextEncoder().encode(value).length];
"""


def tools_by_language(site):
    """The page of each tool in each language, read off the built site: {tool: {language: path}}."""
    found = {}
    for file in sorted(site.rglob("index.html")):
        page = file.read_text("utf-8")
        if tool := re.search(r'data-tool="([^"]+)"', page):
            language = re.search(r'<html[^>]* lang="([^"]+)"', page)[1]
            found.setdefault(tool[1], {})[language] = "/%s/" % file.parent.relative_to(site).as_posix()
    return found


def serve(folder):
    """The built site on this machine, and the list of every address asked for."""
    asked = []

    class Site(http.server.SimpleHTTPRequestHandler):
        # On Windows the type of a file comes from the registry, and a browser runs no
        # script that comes under another type.
        extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".js": "text/javascript"}

        def do_GET(self):
            asked.append(self.path)
            super().do_GET()

        def log_message(self, *args):
            """Says nothing: the list is what the test reads."""

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Site, directory=str(folder)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, asked


class Pages:
    """One browser on the served site, and what a tool on the open page says."""

    def __init__(self, driver, home, asked, out, site):
        self.driver, self.home, self.asked, self.out, self.site = driver, home, asked, out, site
        self.tools = tools_by_language(site)

    def open(self, path):
        """Opens a page and waits until its tool has started."""
        self.driver.get(self.home + path)
        loading = self.verdict()
        if wait_for(lambda: self.driver.execute_script(
                "return !document.querySelector('[data-tool]') || Boolean(document.querySelector("
                "'.tool .waiting, .tool .good, .tool .bad, .tool-made:not([hidden])'))"), True) is not True:
            raise Red("%s: the tool did not start, and says %r" % (path, loading))

    def verdict(self):
        return self.driver.execute_script("return document.querySelector('.tool-verdict')?.textContent ?? ''")

    def text_of(self, selector):
        return self.driver.execute_script("return document.querySelector(arguments[0])?.textContent ?? ''", selector)

    def counts(self, selector=".tool .counts"):
        return self.driver.execute_script(
            "return [...document.querySelectorAll(arguments[0] + ' li')].map((one) => one.textContent)", selector)

    def shown(self, selector):
        """The text of every part of the page the selector names, the hidden ones left out."""
        return self.driver.execute_script(
            "return [...document.querySelectorAll(arguments[0])].filter((one) => one.checkVisibility())"
            ".map((one) => one.textContent)", selector)

    def press(self, name):
        self.driver.find_element("css selector", '[data-do="%s"]' % name).click()

    def put(self, text, box=0):
        """Puts a text in a box the way typing does, with the event the page listens to."""
        self.driver.execute_script("""
          const box = document.querySelectorAll(".tool textarea")[arguments[0]];
          box.value = arguments[1];
          box.dispatchEvent(new Event("input", { bubbles: true }));""", box, text)

    def choose(self, **values):
        self.driver.execute_script("""
          let field;
          for (const [name, value] of Object.entries(arguments[0])) {
            field = document.querySelector(`.tool [name="${name}"]`);
            field.value = value;
          }
          field.dispatchEvent(new Event("input", { bubbles: true }));""", values)

    def pasted_back(self):
        """What the browser's clipboard holds, read by pasting it into the first box."""
        from selenium.webdriver.common.keys import Keys

        self.press("clear")
        box = self.driver.find_element("css selector", ".tool textarea")
        self.driver.execute_script(
            "arguments[0].addEventListener('input', (e) => (window.toldOfPaste = e.inputType), { once: true })", box)
        box.send_keys(Keys.COMMAND if sys.platform == "darwin" else Keys.CONTROL, "v")
        # What page.js knows a paste by, and what the made-up pastes of this test say.
        same("what the browser calls a paste", self.driver.execute_script("return window.toldOfPaste"),
             "insertFromPaste")
        return self.driver.execute_script("return arguments[0].value", box)

    def paste(self, text, left):
        """A paste of `text` that leaves `left` in the box, or nothing when it is None."""
        self.driver.execute_script(PASTES, text, left)

    def type(self, text):
        self.driver.find_element("css selector", ".tool textarea").send_keys(text)

    def picture(self, name):
        self.out.mkdir(parents=True, exist_ok=True)
        self.driver.save_screenshot(str(self.out / ("%s.png" % name)))


def same(what, found, wanted):
    if found != wanted:
        raise Red("%s: %r, and it should be %r" % (what, found, wanted))


def says(pages, what, wanted):
    same(what, wait_for(pages.verdict, wanted), wanted)


# ---- each tool ------------------------------------------------------------------------

def hidden_characters(pages):
    pages.open(HIDDEN["en"])
    says(pages, "an empty box", "Paste or type a text above. Every character you cannot see in it is listed here.")
    pages.put("a" + ZERO_WIDTH_SPACE + "b" + NO_BREAK_SPACE + "c")
    says(pages, "two hidden characters", "2 hidden characters found")
    same("the text without them", pages.text_of(".tool-clean"), "ab c")
    pages.press("copy")
    same("the button after a copy", wait_for(lambda: pages.text_of('[data-do="copy"]'), "Copied"), "Copied")
    same("the copied text, pasted back", pages.pasted_back(), "ab c")
    says(pages, "the text it copied, checked again", "No hidden characters in this text.")
    pages.press("clear")
    pages.paste("x" + ZERO_WIDTH_SPACE, None)
    pages.type("a")
    says(pages, "the key after a paste that put nothing in the box", "No hidden characters in this text.")
    pages.paste("", "x" + ZERO_WIDTH_SPACE)
    says(pages, "a paste that names no text and leaves one in the box", "1 hidden character found")
    pages.press("example")
    same("a message in the hidden characters of the example",
         wait_for(lambda: pages.text_of(".tool-messages .tool-sample"), "I am hidden"), "I am hidden")
    pages.open(HIDDEN["pl"])
    pages.put("x" + ZERO_WIDTH_SPACE * 5)
    says(pages, "five hidden characters in Polish", "Znaleziono 5 ukrytych znak\u00f3w")


def two_texts(pages):
    pages.open(COMPARE["en"])
    pages.put("caf" + E_ACUTE)
    pages.put("caf" + E_ACUTE, box=1)
    says(pages, "one text twice", "The two texts are the same, character by character.")
    pages.put("cafe" + COMBINING_ACUTE, box=1)
    same("one letter written in two ways",
         wait_for(lambda: pages.verdict().startswith("They are the same letters, written in two ways"), True), True)
    pages.put("b")
    says(pages, "two texts", "The two texts are different.")
    pages.put("ab" + chr(10), box=1)
    pages.paste("ab" + chr(13) + chr(10), "ab" + chr(10))
    says(pages, "a pasted line end that the box shows as another one",
         "They differ only in spaces or line ends at the start or at the end.")
    pages.open(COMPARE["pl"])
    pages.put("ok")
    pages.put("ok ", box=1)
    says(pages, "a space at the end, in Polish",
         "R\u00f3\u017cni\u0105 si\u0119 tylko spacjami albo ko\u0144cami wierszy na pocz\u0105tku lub na ko\u0144cu.")


def text_of_length(pages):
    pages.open(LENGTH["en"])
    made = functools.partial(pages.text_of, ".tool-made")
    same("the text made at the start", len(made()), 255)
    pages.choose(length="12", unit="code-points", fill="counterstring")
    same("a counterstring of 12", wait_for(made, "*3*5*7*9*12*"), "*3*5*7*9*12*")
    pages.choose(length="6", unit="bytes", fill="two-byte")
    same("6 bytes of a two-byte letter", wait_for(lambda: len(made().encode("utf-8")), 6), 6)
    pages.choose(length="3", unit="bytes", fill="four-byte")
    same("no emoji of 3 bytes", wait_for(made, ""), "")
    for wrong in ("", "0", "-1", "1.5", "100001"):
        pages.choose(length=wrong, unit="bytes", fill="letters")
        says(pages, "a length of %r" % wrong, "Type a whole number from 1 to 100,000.")
    pages.open(LENGTH["pl"])
    same("the Polish page makes its text too", len(made()), 255)


def character_counter(pages):
    totals = functools.partial(pages.shown, ".tool-totals li")
    lengths = functools.partial(pages.shown, ".tool-units [data-length]")
    against = functools.partial(pages.shown, ".tool-units td[data-against]")
    pages.open(COUNT["en"])
    says(pages, "a page without a limit", "Give a limit to see whether the text fits it.")
    same("an empty box", totals(), ["0 characters", "0 without spaces", "0 words", "0 lines"])
    pages.put("Hi caf" + E_ACUTE + " " + FAMILY)
    wanted = ["9 characters", "7 without spaces", "3 words", "1 line"]
    same("a text with a family in it", wait_for(totals, wanted), wanted)
    same("the same text, as programs count it", lengths(), ["9", "13", "16", "27"])
    same("as the browser measures it", pages.driver.execute_script(MEASURED), [16, 27])
    same("what stands beside them without a limit", against(), [])
    for limit, verdict in (("27", "The text fits the limit, however it is counted."),
                           ("8", "The text is over the limit, however it is counted."),
                           ("13", "Whether the text fits depends on what the limit counts.")):
        pages.choose(limit=limit)
        says(pages, "a limit of %s" % limit, verdict)
    same("each length against the limit", against(), ["4 left", "0 left", "3 too many", "14 too many"])
    for wrong in ("0", "-1", "1.5", "1000001"):
        pages.choose(limit=wrong)
        says(pages, "a limit of %r" % wrong, "Type a whole number from 1 to 1,000,000.")
        same("what stands beside the lengths then", against(), [])
    pages.paste("a" + chr(13) + chr(10) + "b", "a" + chr(10) + "b")
    wanted = ["3 characters", "2 without spaces", "2 words", "2 lines"]
    same("a line end pasted from Windows", wait_for(totals, wanted), wanted)
    pages.put(TOKYO + ZERO_WIDTH_SPACE)
    wanted = ["3 characters", "3 without spaces", "1 line"]
    same("a text without spaces between words", wait_for(totals, wanted), wanted)
    same("what it says about the words and the hidden character",
         [one.split(".")[0] for one in pages.shown(".tool-note")],
         ["Words of languages that put no space between them, such as Chinese, Japanese and Thai, are not counted",
          "1 hidden character found"])
    pages.choose(limit="")
    pages.put("a" * 1_000_001)
    says(pages, "a text that is too long",
         "This text is too long for this page, so nothing was counted. Count it in parts.")
    same("its numbers", {one[0] for one in totals() + lengths()}, {chr(0x2013)})
    pages.open(COUNT["pl"])
    pages.put("a b c")
    wanted = ["5 znak\u00f3w", "3 bez spacji", "3 s\u0142owa", "1 wiersz"]
    same("a text in Polish", wait_for(totals, wanted), wanted)


# ---- what holds for every tool --------------------------------------------------------

def sends_nothing(pages):
    """The promise under every tool, and a page where the same question does get out."""
    for path in [path for paths in TOOLS.values() for path in paths.values()]:
        pages.open(path)
        pages.asked.clear()
        if pages.driver.find_elements("css selector", ".tool textarea"):
            pages.press("example")
            pages.put("a secret" + ZERO_WIDTH_SPACE)
        else:
            pages.choose(length="77", unit="bytes", fill="letters")
        same("%s lets a script send a text" % path,
             pages.driver.execute_async_script(SENDS, "/secret"), "refused")
        same("%s asked the server while a text was checked" % path, pages.asked, [])
    pages.driver.get(pages.home + NO_TOOL)
    pages.asked.clear()
    pages.driver.execute_async_script(SENDS, "/secret")
    if pages.asked != ["/secret"]:
        raise NotMeasured("a page without a tool sent nothing either (%r), so this test sees no request"
                          % pages.asked)


def fits_the_window(pages):
    for name, (width, height) in (("phone", PHONE), ("desktop", DESKTOP)):
        pages.driver.set_window_size(width, height)
        for tool, paths in TOOLS.items():
            for language, path in paths.items():
                pages.open(path)
                look = pages.driver.execute_script(LOOK)
                if look["wide"] > look["view"]:
                    raise Red("%s is %d px wide in a window of %d" % (path, look["wide"], look["view"]))
                if look["top"] > height:
                    raise Red("%s: the tool starts %d px down, below a screen of %d" % (path, look["top"], height))
                if pages.driver.find_elements("css selector", '[data-do="example"]'):
                    pages.press("example")
                pages.picture("%s-%s-%s" % (tool, language, name))


# ---- every language -------------------------------------------------------------------

def answers(pages, tool):
    """What the tool on the open page says to a few texts, one answer for each."""
    if tool == "text-of-length":
        pages.choose(length="0", unit="bytes", fill="letters")
        return [pages.verdict()]
    said = []
    if tool == "character-counter":
        # One letter of two bytes: it is over a limit of one in bytes alone.
        for text, limit in ((E_ACUTE, ""), (E_ACUTE, "0"), (E_ACUTE, "1"), (E_ACUTE, "2"), ("a b " * 2, "1")):
            pages.put(text)
            pages.choose(limit=limit)
            said += [pages.verdict(), " ".join(pages.shown(".tool-totals span"))]
        return said + pages.shown(".tool-units td[data-against]")
    for first in ("a" + ZERO_WIDTH_SPACE, "a" + ZERO_WIDTH_SPACE * 2, "a" + ZERO_WIDTH_SPACE * 5, "a"):
        pages.put(first)
        if tool == "two-texts":
            pages.put("a", box=1)
        said.append(pages.verdict())
    return said


def every_language(pages):
    wrong = []
    for tool, paths in pages.tools.items():
        pages.driver.set_window_size(*PHONE)
        pages.open(paths["en"])
        english = answers(pages, tool)
        for language, path in paths.items():
            pages.open(path)
            look = pages.driver.execute_script(LOOK)
            if look["wide"] > look["view"]:
                wrong.append("%s is %d px wide in a window of %d" % (path, look["wide"], look["view"]))
            if look["top"] > PHONE[1]:
                wrong.append("%s: the tool starts %d px down a phone" % (path, look["top"]))
            said = answers(pages, tool)
            if tool == "character-counter" and (cut := pages.driver.execute_script(CUT)) > 0:
                wrong.append("%s: %d px of the table is out of its frame on a phone" % (path, cut))
            for ours, theirs in zip(said, english):
                if not ours or "{" in ours or "undefined" in ours:
                    wrong.append("%s answers %r" % (path, ours))
                elif language != "en" and ours == theirs:
                    wrong.append("%s answers in English: %r" % (path, ours))
    for width in BAR_WIDTHS:
        pages.driver.set_window_size(width, DESKTOP[1])
        for path in pages.tools["two-texts"].values():
            pages.open(path)
            wrong += ["%s at %d px, the bar: %s" % (path, width, one) for one in pages.driver.execute_script(BAR)]
    if wrong:
        raise Red("; ".join(wrong))
    pages.driver.execute_script("document.querySelector('.nav a').textContent = 'a word '.repeat(40)")
    if not pages.driver.execute_script(BAR):
        raise NotMeasured("a bar with a link of eighty words fits too, so this test sees no fault in one")


def no_page_scrolls_sideways(pages):
    pages.driver.set_window_size(*NARROWEST)
    wrong = []
    for file in sorted(pages.site.rglob("index.html")):
        path = "/" + file.relative_to(pages.site).as_posix()
        pages.driver.get(pages.home + path)
        if (over := pages.driver.execute_script(WIDER)) > 0:
            wrong.append("%s by %d px" % (path, over))
    if wrong:
        raise Red("in the narrowest window these scroll sideways: %s" % ", ".join(wrong))
    pages.driver.execute_script("document.body.append(Object.assign(document.createElement('div'), "
                                "{ textContent: 'wide'.repeat(400), style: 'white-space: pre' }))")
    if not pages.driver.execute_script(WIDER):
        raise NotMeasured("a page with a line of 1600 letters does not scroll either, so this test sees no fault")


CHECKS = (hidden_characters, two_texts, text_of_length, character_counter, sends_nothing, fits_the_window,
          every_language, no_page_scrolls_sideways)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("site", type=Path)
    parser.add_argument("--browsers", default="chrome,firefox")
    parser.add_argument("--out", type=Path, default=ROOT / "target" / "tmp" / "site-tools")
    args = parser.parse_args(argv)
    for path in [path for paths in TOOLS.values() for path in paths.values()]:
        if not (args.site / path.strip("/") / "index.html").is_file():
            parser.error("%s has no page %s" % (args.site, path))
    tools = tools_by_language(args.site)
    if sorted(len(paths) for paths in tools.values()) != [len(tools["two-texts"])] * len(TOOLS):
        parser.error("%s has not every tool in every language: %s" % (args.site, tools))
    server, asked = serve(args.site)
    home = "http://127.0.0.1:%d" % server.server_address[1]

    def run(browser, log):
        with headless(browser, log) as driver:
            pages = Pages(driver, home, asked, args.out / browser, args.site)
            for check in CHECKS:
                check(pages)
                log(check.__name__)

    try:
        return in_every_browser(args.browsers, run)
    finally:
        server.shutdown()


if __name__ == "__main__":
    sys.exit(main())
