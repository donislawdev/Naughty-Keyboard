// "Tools", drawn in place of the panel.
//
// The program's Tools window drawn in the panel, opened from the Tools link
// at the panel's foot: the inspector of a text and the comparison of two.
// What the boxes hold, what the texts come to and what a key does are the
// module's (`tools.rs` in crates/nkb-web). The layout is the program's
// (`tools.slint`) in one column: the tool, its boxes, what they come to, and
// the list of characters, a row on two lines where the program has columns.
//
// A box is a line like the query line and not a text field, which would
// change the line ends of what is pasted into it. The browser says a paste
// with an event of its own, which the panel hears for the whole document
// (panel.js), so a paste goes into the box with the keyboard wherever the
// focus stands in the window.
//
// The list holds a row for every character of a text, 65 536 at most. Its
// rows stand in chunks as tall as their rows whether they are drawn or not,
// so the list scrolls as one and draws only the chunks near the view.

import { button, element, line, pill } from "./parts.js";
import {
  closeOnEscape, dialog, drawWindow, hintBar, keepKeyboardOn, modifiersOf, windowHead,
} from "./window.js";

/** How many rows a chunk of the list holds: the style sheet's `.chunk` is as tall. */
const CHUNK = 100;

// The keys that scroll the list from a box, as they do in the program's
// window: how far, from the height of a row and of what is in view.
const SCROLLS = new Map(Object.entries({
  ArrowDown: (row) => row,
  ArrowUp: (row) => -row,
  PageDown: (row, view) => view - row,
  PageUp: (row, view) => row - view,
  Home: () => -Infinity,
  End: () => Infinity,
}));

/** One row: a character on two lines, or the heading of a change. */
function characterRow(spec, at, count) {
  const row = element("div", spec.heading ? "character heading" : "character");
  row.setAttribute("role", "listitem");
  row.setAttribute("aria-posinset", String(at + 1));
  row.setAttribute("aria-setsize", String(count));
  if (spec.heading) {
    row.append(line("small", spec.name));
    return row;
  }
  const named = element("div", "row");
  if (spec.codePoint) {
    named.append(element("span", "small mono", spec.codePoint));
  }
  named.append(line(spec.broken ? "said grow risk" : "said grow", spec.name));
  const glyph = element("span", spec.mark ? "glyph mono mark" : "glyph mono", spec.shown);
  glyph.dir = "ltr";
  row.append(glyph, named, line("small muted", spec.detail));
  return row;
}

/** Draws the chunks near what is in view, and empties the ones far from it. */
function fill(list, tools) {
  const chunks = list.querySelectorAll(".chunk");
  const tall = chunks.length > 1 ? chunks[0].offsetHeight : 0;
  const nearFrom = tall ? Math.floor(list.scrollTop / tall) - 1 : 0;
  const nearTo = tall ? Math.floor((list.scrollTop + list.clientHeight) / tall) + 1 : 0;
  chunks.forEach((chunk, at) => {
    // The last chunk has no height of its own but its rows'.
    const near = (at >= nearFrom && at <= nearTo) || at === chunks.length - 1;
    if (near && !chunk.firstChild) {
      const first = at * CHUNK;
      chunk.append(...tools.rowsFrom(first, CHUNK).map(
        (row, place) => characterRow(row, first + place, tools.count)));
    } else if (!near && chunk.firstChild) {
      chunk.replaceChildren();
    }
  });
}

/** The list, its chunks empty until it stands in the document and has a height. */
function characters(tools) {
  const list = element("div", "characters");
  if (!tools.count) {
    list.append(element("div", "body empty", tools.empty));
    return list;
  }
  list.setAttribute("role", "list");
  list.setAttribute("aria-label", tools.heading);
  for (let first = 0; first < tools.count; first += CHUNK) {
    const left = tools.count - first;
    // The last chunk is as tall as its own rows, which are always drawn.
    list.append(element("div", left >= CHUNK ? "chunk" : "chunk last"));
  }
  list.addEventListener("scroll", () => fill(list, tools));
  return list;
}

/** Scrolls the list of the window `made` by a key pressed in a box: true when it did. */
function scrolled(made, event) {
  const by = SCROLLS.get(event.key);
  const list = made.querySelector(".characters");
  const row = list.querySelector(".character");
  if (!by || !row || event.ctrlKey || event.altKey || event.metaKey) {
    return false;
  }
  const to = list.scrollTop + by(row.offsetHeight, list.clientHeight);
  list.scrollTop = Math.max(0, Math.min(to, list.scrollHeight));
  return true;
}

/** A box: what was typed or pasted, stand-ins marked, and the caret at its end. */
function textBox(spec, made, on) {
  const box = element("div", "query box");
  box.classList.toggle("keyboard", spec.keyboard);
  box.tabIndex = 0;
  box.dataset.does = "tools-key";
  box.dataset.value = spec.part;
  box.setAttribute("role", "textbox");
  box.setAttribute("aria-multiline", "true");
  box.setAttribute("aria-label", spec.label);
  box.setAttribute("aria-placeholder", spec.placeholder);
  const held = element("span", "held mono");
  held.dir = "ltr";
  for (const piece of spec.pieces) {
    held.append(element("span", piece.mark ? "mark" : "", piece.text));
  }
  box.append(held, element("span", "caret"));
  if (spec.empty) {
    const invites = element("span", "muted", spec.placeholder);
    invites.setAttribute("aria-hidden", "true");
    box.append(invites);
  }
  box.addEventListener("focus", () => {
    if (!spec.keyboard) {
      on("tools-click", { part: spec.part, at: 0 });
    }
  });
  box.addEventListener("keydown", (event) => {
    if (event.isComposing || event.key === "Tab") {
      return;
    }
    if (scrolled(made, event)
      || on("tools-key", { key: event.key, modifiers: modifiersOf(event) }) === true) {
      event.preventDefault();
    }
  });
  return box;
}

/** A box under its label, with what clears it and what is to be said of it. */
function boxOf(spec, at, made, on) {
  const whole = element("div", "boxed");
  const box = textBox(spec, made, on);
  const head = element("div", "row");
  const clear = button({ label: spec.clear, does: "tools-clear", value: String(at), enabled: !spec.empty },
    () => {
      // The keyboard goes to the box, for the next text.
      box.focus({ preventScroll: true });
      on("tools-click", { part: "clear", at });
    });
  head.append(element("div", "small grow", spec.label), clear);
  whole.append(head, box);
  if (spec.note) {
    whole.append(element("div", "small muted", spec.note));
  }
  if (spec.warning) {
    whole.append(element("div", "small risk", spec.warning));
  }
  return whole;
}

/** The two tools side by side, the one in use filled. */
function toolSwitch(tools, made, on) {
  const group = element("div", "switch");
  group.setAttribute("role", "radiogroup");
  group.setAttribute("aria-label", tools.heading);
  tools.tools.forEach((tool, at) => {
    const option = button({ label: tool.label, does: "tools-tool", value: String(at),
      action: tool.detail, primary: tool.on }, () => {
      // The keyboard goes to the box of the tool, which is there to type into.
      made.querySelector(".query.keyboard").focus({ preventScroll: true });
      on("tools-click", { part: "tool", at });
    });
    option.setAttribute("role", "radio");
    option.setAttribute("aria-checked", tool.on ? "true" : "false");
    group.append(option);
  });
  return group;
}

/** What the texts come to: the verdict of the comparison, and the facts. */
function answers(tools) {
  const band = element("section", "band");
  if (tools.verdict) {
    const said = element("div", "row");
    if (tools.verdict.pill) {
      said.append(pill(tools.verdict.pill));
    }
    said.append(element("div", "grow body", tools.verdict.sentence));
    band.append(said);
  }
  if (tools.facts.length) {
    const facts = element("dl", "facts");
    for (const fact of tools.facts) {
      facts.append(element("dt", "small muted", fact.label), element("dd", "small wrap", fact.value));
    }
    band.append(facts);
  }
  return band;
}

function toolsWindow(tools, on) {
  const made = dialog(tools.heading);
  const close = () => on("tools-close");
  const head = windowHead(tools.heading, tools.close, "tools-close", close);
  const texts = element("section", "band");
  texts.append(toolSwitch(tools, made, on),
    ...tools.boxes.map((spec, at) => boxOf(spec, at, made, on)));
  const body = element("div", "tools-body");
  body.append(texts, answers(tools), characters(tools));

  keepKeyboardOn(made, () => made.querySelector(".query.keyboard"));
  closeOnEscape(made, close);
  made.append(head, body);
  if (tools.note) {
    const status = element("section", "status");
    status.append(element("p", "said risk", tools.note));
    made.append(status);
  }
  made.append(hintBar(tools.hints));
  return made;
}

/**
 * Draws the Tools window in place of the panel. The keyboard is the box's the
 * keys go to, unless something else in the window had it.
 */
export function renderTools(root, tools, on, kept) {
  drawWindow(root, toolsWindow(tools, on), kept, { list: ".characters", first: ".query.keyboard" });
  const list = root.querySelector(".characters");
  fill(list, tools);
  // A box shows the end of its text, where the keys type.
  for (const box of root.querySelectorAll(".query.box")) {
    box.scrollTop = box.scrollHeight;
  }
}
