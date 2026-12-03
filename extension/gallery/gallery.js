// The states of the side panel, as models for its view: every band empty and
// full, every pill and verdict, long text and right-to-left text, and what the
// panel says when the browser gives it no shortcut or no access. The words are
// the program's where the program has them and the extension's own otherwise.
// What the render test measures on each is in extension/tests/panel_render.py.

"use strict";

const WIDTHS = [320, 480];

const KEY_NAMES = [
  "Type the value shown", "Go back one value and type it", "Repeat last value", "Skip value",
  "Back one value", "Restart pack", "Next pack", "Previous pack", "Find a value",
  "Copy report block", "Show or hide the panel",
];
const KEY_LETTERS = ["N", "P", "R", "S", "A", "0", "X", "Z", "Space", "B", "H"];

function keys(set, open = true) {
  return {
    fold: { label: "Shortcuts", open, does: "fold-keys", action: "Show or hide the list of shortcuts" },
    rows: KEY_NAMES.map((name, at) => (set(KEY_LETTERS[at])
      ? { chord: "Alt+Shift+" + KEY_LETTERS[at], name }
      : { chord: "Not set", name, unset: true })),
    change: { label: "Set shortcuts", does: "change-shortcuts",
      action: "Open the browser's page of shortcuts, where you choose the shortcut of each action" },
  };
}

// Chrome on Windows and Linux gives none of the four it is offered, since they
// are its own shortcuts there, and the tester sets every one.
const CHROME_FIRST = keys(() => false);
// Firefox gives all but the three that open its menus.
const FIREFOX = keys((letter) => !["B", "H", "S"].includes(letter));

const CHOICES = [{
  label: "Each value",
  chosen: 0,
  options: [
    { label: "Replace the field", does: "way", value: "replace",
      action: "Type each value in place of everything the field holds" },
    { label: "Insert at cursor", does: "way", value: "insert",
      action: "Type each value where the cursor is, keeping what the field holds" },
  ],
}];

function plain(text) {
  return [{ text }];
}

function next(index, total, value) {
  return {
    heading: "Alt+Shift+N types: value " + index + " of " + total,
    back: { label: String(index - 1), arrow: "back", does: "back-one-value", enabled: index > 1,
      action: "Back one value, without typing it" },
    skip: { label: String(index + 1), arrow: "skip", does: "skip-value", enabled: index < total,
      action: "Skip this value, without typing it" },
    value,
  };
}

function copy(does, action, done) {
  return { label: "Copy", does, action, done };
}

const KOWALSKI = {
  name: "Trailing no-break space",
  pills: [{ text: "offensive", tone: "risk" }],
  copy: copy("copy-next", "Copy the next value"),
  preview: [{ text: "Kowalski" }, { text: "\u2423", mark: true }],
  facts: [],
  breaks: "A no-break space at the end survives the trim of most forms, so the name is saved with it and no search finds it.",
  lines: ["Alt+Shift+P goes back and types value 6", "Alt+Shift+R types value 7 again"],
};

function folded(open) {
  return { label: "Last sent", open, does: "fold-last", action: "Show or hide the whole value" };
}

function sent(kept, extra = {}) {
  return {
    name: "Three zero-width spaces",
    target: "into \u201cEmail\u201d, an email field, on shop.example/checkout",
    preview: [{ text: "ab" }, { text: "\u2423\u2423\u2423", mark: true }, { text: "cd" }],
    facts: ["zero-width \u00d7 3"],
    lines: ["unicode-text/zero-width-spaces",
      "graphemes: 7, code points: 7, bytes: 13, UTF-16 units: 7"],
    pills: [{ text: "offensive", tone: "risk" }, { text: "cleared first" }],
    kept,
    ...extra,
  };
}

const WHOLE = {
  pill: { text: "kept whole", tone: "ok" },
  sentence: "The field holds the value as it was typed.",
  notes: [],
};

const CUT = {
  pill: { text: "cut at its limit", tone: "risk" },
  sentence: "The field kept 50 of 63 UTF-16 units: its limit cut the value.",
  notes: ["The page declares: maxlength 50, required, pattern [A-Za-z ]+",
    "The browser's own check fails: too long. It says: \u201cPlease shorten this text to 50 characters or less.\u201d"],
};

const REPORT = [
  "Value:    unicode-text/zero-width-spaces @ pack 1.0",
  "Name:     Three zero-width spaces",
  "Typed:    ab\\u200B\\u200B\\u200Bcd",
  "Shape:    zero-width x 3",
  "Size:     7 graphemes, 7 code points, 13 bytes",
  "Breaks:   Counters disagree.",
  "Target:   shop.example/checkout, field \u201cEmail\u201d (input type=email)",
  "Kept:     cut at its limit, 50 of 63 UTF-16 units",
  "Tool:     Naughty Keyboard 0.5.0, browser extension",
].join("\n");

function last(open, value, report = null) {
  return {
    fold: folded(open),
    empty: "Nothing sent yet. Put the cursor in any field and press Alt+Shift+N.",
    copy: copy("copy-last", "Copy the last sent value"),
    value,
    report,
  };
}

function report(open, done) {
  return {
    fold: { label: "Report block", open, does: "fold-report", action: "Show or hide the report block" },
    copy: copy("copy-report", "Copy the report block", done),
    text: REPORT,
  };
}

function panel(fields) {
  return {
    title: "unicode-text",
    opens: { label: "", does: "open-values", action: "Find a value" },
    counter: "7 / 34",
    next: next(8, 34, KOWALSKI),
    last: last(false, sent(WHOLE)),
    choices: CHOICES,
    keys: FIREFOX,
    said: [],
    ...fields,
  };
}

const STATES = {
  "first-run-chrome": panel({
    title: "whitespace",
    counter: "0 / 12",
    next: next(1, 12, { ...KOWALSKI, name: "Trailing space", pills: [], lines: [],
      preview: [{ text: "Kowalski" }, { text: "\u2423", mark: true }],
      breaks: "A space at the end of a name." }),
    last: last(false, null),
    keys: CHROME_FIRST,
    said: [{
      text: "Chrome gave none of the shortcuts: Alt+Shift+N, P, R and B are its own here. Set them once on its page of shortcuts.",
      tone: "risk",
      button: { label: "Set shortcuts", does: "change-shortcuts" },
    }],
  }),
  "next-and-folded": panel({}),
  "last-whole": panel({ last: last(true, sent(WHOLE)) }),
  "last-cut": panel({ last: last(true, sent(CUT)) }),
  "report-open": panel({ last: last(true, sent(CUT), report(true)), keys: { ...FIREFOX, fold: { ...FIREFOX.fold, open: false } } }),
  "report-copied": panel({ last: last(true, sent(CUT), report(true, "Copied")), said: [{ text: "Report block of unicode-text/zero-width-spaces copied." }] }),
  "password": panel({
    last: last(true, sent({
      pill: { text: "not read" },
      sentence: "A password field is never read, so what it kept is not known.",
      notes: ["The browser's own check fails: too short."],
    }, { target: "into \u201cPassword\u201d, a password field, on shop.example/account" })),
  }),
  "end-of-pack": panel({
    counter: "34 / 34",
    next: { ...next(35, 34, null), heading: "Alt+Shift+N: end of pack (34/34)" },
    said: [{ text: "End of pack (34/34). Press again to start over." }],
  }),
  "refusals": panel({
    said: [
      { text: "The field is in a frame from pay.example, which the extension may not enter. Nothing was typed.",
        tone: "risk", button: { label: "Allow pay.example", does: "allow-origin", value: "https://pay.example" } },
      { text: "Nothing has the focus on this page, so nothing was typed. Click into a field and press again." },
      { text: "The panel can type only on a page where you pressed one of the extension's shortcuts first." },
    ],
  }),
  "long-text": panel({
    title: "a-pack-from-the-team-folder-with-a-very-long-name-that-does-not-fit",
    counter: "123 / 4567",
    next: next(124, 4567, {
      ...KOWALSKI,
      name: "A value whose name is far longer than any line of the panel can hold at once",
      pills: [{ text: "offensive", tone: "risk" }, { text: "pair 1 of 2" }],
      preview: plain("\u05e9\u05dc\u05d5\u05dd world - a right-to-left start and a long tail that the preview cuts at the edge"),
      breaks: "A sentence of what the value breaks that runs well past the two lines the band gives it, so that its end is cut and stands whole only in the tooltip, which is what the panel promises for every text it cuts.",
    }),
  }),
};

function draw() {
  const gallery = document.getElementById("gallery");
  const heard = [];
  globalThis.heard = heard;
  // One state as the whole page, the way the browser shows the panel:
  // `gallery.html?state=refusals`.
  const only = new URLSearchParams(location.search).get("state");
  if (only) {
    const root = document.createElement("main");
    gallery.replaceWith(root);
    globalThis.nkbPanelView.render(root, STATES[only], (does, value) => heard.push([only, does, value]));
    document.body.dataset.drawn = "yes";
    return;
  }
  for (const width of WIDTHS) {
    for (const [name, model] of Object.entries(STATES)) {
      const frame = document.createElement("div");
      frame.className = "frame w" + width;
      frame.dataset.state = name;
      frame.dataset.width = String(width);
      const caption = document.createElement("div");
      caption.className = "caption";
      caption.textContent = name + " @ " + width;
      const root = document.createElement("main");
      frame.append(caption, root);
      gallery.append(frame);
      globalThis.nkbPanelView.render(root, model, (does, value) => heard.push([name, does, value]));
    }
  }
  document.body.dataset.drawn = "yes";
}

draw();
