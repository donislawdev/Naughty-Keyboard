// The states of the side panel, drawn by the panel's own view. The models
// come from the module (states.js, written by a test of crates/nkb-web from
// real presses), so the gallery shows what the panel shows, in its words. This
// script adds what only the panel's script makes: the list of shortcuts the
// browser gives, a panel whose module did not load, and one state stretched
// to texts longer and from right to left, which no built-in pack holds. What
// the render test measures on each is in extension/tests/panel_render.py.

"use strict";

const WIDTHS = [320, 480];

// What the browser calls each command of the extension, from its messages.
const KEY_NAMES = {
  "next-value": "Type the next value",
  "previous-value": "Go back one value and type it",
  "repeat-last": "Type the same value again",
  "skip-value": "Skip a value",
  "back-one-value": "Go back one value",
  "restart-pack": "Start the pack again",
  "next-pack": "Next pack",
  "previous-pack": "Previous pack",
  "open-packs": "Find a value",
  "copy-report": "Copy a report of the last value",
  "toggle-visibility": "Show or hide the panel",
};

// The list of shortcuts, as panel.js builds it from the browser's commands:
// `shortcuts` is what the state's browser gives each (gallery.rs), and
// `taken` the module's word on the ones a menu of the browser takes.
function keys(shortcuts, taken, open = true) {
  return {
    fold: { label: "Shortcuts", open, does: "fold-keys", action: "Show or hide the list of shortcuts" },
    rows: Object.entries(KEY_NAMES).map(([action, name]) => (shortcuts[action]
      ? { chord: shortcuts[action], name, taken: taken?.actions.includes(action) ?? false }
      : { chord: "Not set", name, unset: true })),
    change: { label: "Set shortcuts", does: "change-shortcuts",
      action: "Open the browser's page of shortcuts, where you choose the shortcut of each action" },
    warning: taken?.said,
  };
}

/** A model with its texts made long, and a value that starts right to left. */
function stretched(model) {
  const long = structuredClone(model);
  long.title = "A pack from the team folder with a name far longer than the panel is wide";
  long.counter = "1234 / 4567";
  long.next.heading = "Alt+Shift+N types: value 1235 of 4567";
  const value = long.next.value;
  value.name = "A value whose name is far longer than any line of the panel can hold at once";
  value.preview = [{ text: "\u05e9\u05dc\u05d5\u05dd world - a right-to-left start and a long tail that the preview cuts at the edge" }];
  value.breaks = "A sentence of what the value breaks that runs well past the two lines the band gives it, so that its end is cut and stands whole only in the tooltip, which is what the panel promises for every text it cuts.";
  return long;
}

function states() {
  const out = {};
  for (const [name, state] of Object.entries(globalThis.nkbGalleryStates)) {
    out[name] = {
      ...state.model, keys: keys(state.shortcuts, state.model.taken),
      find: state.find ?? null, generator: state.generator ?? null,
      folder: state.folder ?? null, about: state.about ?? null, check: state.check ?? null,
      // The view asks for the rows it draws, as it asks the module in the panel.
      tools: state.tools ? { ...state.tools,
        rowsFrom: (first, many) => state.tools.rows.slice(first, first + many) } : null,
    };
  }
  out["long-text"] = stretched(out["next-and-folded"]);
  // The same warning with the list folded: it stands, with the way out.
  const warned = globalThis.nkbGalleryStates["menus-take-shortcuts"];
  out["menus-take-shortcuts-folded"] = {
    ...out["menus-take-shortcuts"], keys: keys(warned.shortcuts, warned.model.taken, false),
  };
  // What panel.js draws when the module did not load, with its message.
  out["module-failed"] = {
    title: "Naughty Keyboard", opens: null, counter: "", next: null, last: null, choices: [],
    keys: keys(globalThis.nkbGalleryStates["first-run-firefox"].shortcuts, null),
    said: [{ text: "The panel could not start: out of memory. Reinstall the extension.", tone: "risk" }],
  };
  return out;
}

function draw() {
  const STATES = states();
  const gallery = document.getElementById("gallery");
  const heard = [];
  globalThis.heard = heard;
  // One state as the whole page, the way the browser shows the panel:
  // `gallery.html?state=report-open`.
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
      frame.className = "frame w" + width
        + (model.find || model.generator || model.folder || model.about || model.tools || model.check
          ? " finding" : "");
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
