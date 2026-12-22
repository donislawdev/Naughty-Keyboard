// "Length limit", drawn in place of the panel.
//
// The program's length limit window drawn in the panel as "Find a value" is,
// opened from that window's row of the limit: the two numbers, the unit, the
// values they give and the main action. What a key does and what the list
// holds are the module's (`limit.rs` in crates/nkb-web), the layout is the
// program's (`limit.slint`): the labels in a column of their own, the numbers
// and the unit in the next.
//
// Each number is a line like the query line, for the same reason, and each
// takes the keyboard on its own: Tab is the browser's, as it is the toolkit's
// in the program's window. The line that gets the keyboard says so with a
// click on its part, so the digits go where the keyboard is. An empty line
// says nothing: the window opens from a choice made in the panel, so the
// keyboard is the panel's already.

import { button, element, line, pill } from "./parts.js";
import {
  closeOnEscape, dialog, drawWindow, hintBar, keepKeyboardOn, listName, modifiersOf, windowHead,
} from "./window.js";

/** The line of one number, holding the keyboard. */
function numberLine(number, on) {
  const kinds = ["query", "number", number.keyboard ? "keyboard" : "", number.fault ? "fault" : ""];
  const made = element("div", kinds.filter(Boolean).join(" "));
  made.tabIndex = 0;
  made.dataset.does = "limit-key";
  made.dataset.value = number.part;
  made.setAttribute("role", "textbox");
  made.setAttribute("aria-label", number.label);
  if (number.fault) {
    made.setAttribute("aria-invalid", "true");
  }
  // No tooltip, for the query line's reason (`queryLine` in find.js).
  made.append(element("span", "typed", number.digits), element("span", "caret"));
  made.addEventListener("focus", () => {
    if (!number.keyboard) {
      on("limit-click", { part: number.part, at: 0 });
    }
  });
  made.addEventListener("keydown", (event) => {
    if (event.isComposing || event.key === "Tab") {
      return;
    }
    if (on("limit-key", { key: event.key, modifiers: modifiersOf(event) }) === true) {
      event.preventDefault();
    }
  });
  return made;
}

/** One value of the limit: its name, its length and the side it is on. */
function limitRow(spec, at, on, id) {
  const row = element("div", spec.selected ? "pick selected" : "pick");
  row.id = id;
  row.setAttribute("role", "option");
  row.setAttribute("aria-selected", spec.selected ? "true" : "false");
  const named = element("div", "row line");
  named.append(line("name grow", spec.name));
  if (spec.length) {
    named.append(element("span", "small muted", spec.length));
  }
  named.append(pill({ text: spec.side, tone: spec.outside ? "risk" : undefined }));
  row.append(named);
  row.addEventListener("click", () => on("limit-click", { part: "row", at }));
  return row;
}

function limiter(limit, on) {
  const list = listName("nkb-limit");
  const made = dialog(limit.heading);
  const close = () => on("limit-click", { part: "close", at: 0 });
  const head = windowHead(limit.heading, limit.close, "limit-close", close);

  const form = element("section", "band form");
  for (const number of limit.numbers) {
    form.append(element("div", "small", number.label), numberLine(number, on));
  }
  const group = element("div", "switch");
  group.setAttribute("role", "radiogroup");
  group.setAttribute("aria-label", limit.unit);
  limit.units.forEach((unit, at) => {
    const option = button({ label: unit.label, does: "limit-unit", value: String(at), primary: unit.on },
      () => on("limit-click", { part: "unit", at }));
    option.setAttribute("role", "radio");
    option.setAttribute("aria-checked", unit.on ? "true" : "false");
    group.append(option);
  });
  // The account stays while it is empty, so the list starts on one line
  // whether the numbers make a limit or not.
  form.append(element("div", "small", limit.unit), group,
    line("small muted account", limit.account));
  const rows = element("div", "find-list limit-list");
  rows.id = list;
  rows.setAttribute("role", "listbox");
  rows.setAttribute("aria-label", limit.heading);
  if (limit.lines.length) {
    rows.append(...limit.lines.map((row, at) => limitRow(row, at, on, list + "-" + at)));
  } else {
    rows.append(element("div", "body empty", limit.empty));
  }

  // The main action stands in the window's corner, at the foot of the keys.
  const use = button({ label: limit.use, does: "limit-use", primary: true, enabled: limit.usable },
    () => on("limit-click", { part: "use", at: 0 }));
  const hints = hintBar(limit.hints, use);

  keepKeyboardOn(made, () => made.querySelector(".query.keyboard"));
  closeOnEscape(made, close);
  made.append(head, form, rows, hints);
  return made;
}

/**
 * Draws the length limit window in place of the panel. The keyboard is the
 * number's the digits go to, unless something else in the window had it.
 */
export function renderLimit(root, limit, on, kept) {
  drawWindow(root, limiter(limit, on), kept, { list: ".limit-list", first: ".query.keyboard" });
}
