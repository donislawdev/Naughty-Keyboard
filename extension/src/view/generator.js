// The generators, drawn in place of the panel.
//
// The program's generator window drawn in the panel as "Find a value" is,
// opened from one of that window's first rows: the lines of a rule, its
// choices, the values that test it and the main action. What a key does and
// what the list holds are the module's (`generator.rs` in crates/nkb-web), the
// layout is the program's (`generator.slint`): the labels in a column of their
// own, the lines and the choices in the next. A length limit, a range of
// numbers and a range of days differ in what the module lists, not here.
//
// Each line is a line like the query line, for the same reason, and each
// takes the keyboard on its own: Tab is the browser's, as it is the toolkit's
// in the program's window. The line that gets the keyboard says so with a
// click on its part, so the digits go where the keyboard is. An empty line
// says nothing: the window opens from a choice made in the panel, so the
// keyboard is the panel's already.

import { button, element, line, pill } from "./parts.js";
import {
  closeOnEscape, dialog, drawWindow, hintBar, keepKeyboardOn, listName, modifiersOf, windowHead,
} from "./window.js";

/** Hands a key press to the module, but for the browser's own Tab: `choice` is
 *  the choice with the keyboard, or nothing for a line. A key the window took
 *  is done with, so nothing around it hears it again. */
function keyed(event, on, choice) {
  if (event.isComposing || event.key === "Tab") {
    return;
  }
  if (on("generator-key", { key: event.key, modifiers: modifiersOf(event), choice }) === true) {
    event.preventDefault();
    event.stopPropagation();
  }
}

/** One line to type into, holding the keyboard. */
function typedLine(spec, at, on) {
  const kinds = ["query", "form-line", spec.keyboard ? "keyboard" : "", spec.fault ? "fault" : ""];
  const made = element("div", kinds.filter(Boolean).join(" "));
  made.tabIndex = 0;
  made.dataset.does = "generator-key";
  made.dataset.value = String(at);
  made.setAttribute("role", "textbox");
  made.setAttribute("aria-label", spec.label);
  if (spec.fault) {
    made.setAttribute("aria-invalid", "true");
  }
  // No tooltip, for the query line's reason (`queryLine` in find.js).
  made.append(element("span", "typed", spec.text), element("span", "caret"));
  made.addEventListener("focus", () => {
    if (!spec.keyboard) {
      on("generator-click", { part: "line", at });
    }
  });
  made.addEventListener("keydown", (event) => keyed(event, on));
  return made;
}

/**
 * One choice, its options side by side. Tab stops at the option in effect
 * alone, and the arrows change it from there, as in the program's window and
 * as assistive technology expects of a group of radio buttons.
 */
function choiceSwitch(choice, at, on) {
  const group = element("div", "switch");
  group.setAttribute("role", "radiogroup");
  group.setAttribute("aria-label", choice.label);
  choice.options.forEach((spec, option) => {
    const value = at + "-" + option;
    const made = button({ label: spec.label, does: "generator-option", value, primary: spec.on },
      () => on("generator-click", { part: "option", at, option }));
    made.setAttribute("role", "radio");
    made.setAttribute("aria-checked", spec.on ? "true" : "false");
    made.tabIndex = spec.on ? 0 : -1;
    group.append(made);
  });
  group.addEventListener("keydown", (event) => keyed(event, on, at));
  return group;
}

/** One value of the rule: its name, what it is and what the field does with it. */
function valueRow(spec, at, on, id) {
  const row = element("div", spec.selected ? "pick selected" : "pick");
  row.id = id;
  row.setAttribute("role", "option");
  row.setAttribute("aria-selected", spec.selected ? "true" : "false");
  const named = element("div", "row line");
  named.append(line("name grow", spec.name));
  if (spec.detail) {
    named.append(line("small detail", spec.detail));
  }
  named.append(pill({ text: spec.side, tone: spec.refused ? "risk" : undefined }));
  row.append(named);
  row.addEventListener("click", () => on("generator-click", { part: "row", at }));
  return row;
}

function generatorWindow(generator, on) {
  const list = listName("nkb-generator");
  const made = dialog(generator.heading);
  const close = () => on("generator-click", { part: "close" });
  const head = windowHead(generator.heading, generator.close, "generator-close", close);

  const form = element("section", "band form");
  generator.lines.forEach((spec, at) => {
    form.append(element("div", "small", spec.label), typedLine(spec, at, on));
  });
  generator.choices.forEach((choice, at) => {
    form.append(element("div", "small", choice.label), choiceSwitch(choice, at, on));
  });
  // The account stays while it is empty, so the list starts on one line
  // whether there are values or not.
  form.append(line("small muted account", generator.account));
  const rows = element("div", "find-list generator-list");
  rows.id = list;
  rows.setAttribute("role", "listbox");
  rows.setAttribute("aria-label", generator.heading);
  if (generator.values.length) {
    rows.append(...generator.values.map((row, at) => valueRow(row, at, on, list + "-" + at)));
  } else {
    rows.append(element("div", "body empty", generator.empty));
  }

  // The main action stands in the window's corner, at the foot of the keys.
  const use = button({ label: generator.use, action: generator.useAction, does: "generator-use",
    primary: true, enabled: generator.usable }, () => on("generator-click", { part: "use" }));
  const hints = hintBar(generator.hints, use);

  keepKeyboardOn(made, () => made.querySelector(".query.keyboard"));
  closeOnEscape(made, close);
  made.append(head, form, rows, hints);
  return made;
}

/**
 * What has the keyboard after a drawing, from what had it before: the choice
 * keeps it, on the option in effect now, whichever that is.
 */
function onTheChoice(kept, choices) {
  if (kept?.[0] !== "generator-option") {
    return kept;
  }
  const [at] = String(kept[1]).split("-");
  return [kept[0], at + "-" + (choices[at]?.options.findIndex((option) => option.on) ?? 0)];
}

/**
 * Draws the generator window in place of the panel. The keyboard is the line's
 * the digits go to, unless something else in the window had it.
 */
export function renderGenerator(root, generator, on, kept) {
  drawWindow(root, generatorWindow(generator, on), onTheChoice(kept, generator.choices),
    { list: ".generator-list", first: ".query.keyboard" });
}
