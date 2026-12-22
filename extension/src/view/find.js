// "Find a value", drawn in place of the panel.
//
// The program's value window drawn in the panel, in place of the panel while
// it is open: its heading, the query line, the list and the keys it takes.
// What the list holds, which row is selected and what a key does are the
// module's - the program's own picker (`find.rs` in crates/nkb-web) - and
// the view draws the rows as the program's list does (`list.slint`).
//
// The query line is not a text field, for the reason the program's is not
// (`OBS-145`): a field pastes on its own, and the extension reads no
// clipboard. It is a line that holds the keyboard, shows what was typed with
// a caret after it, and hands every key to `on("find-key")`, which answers
// whether the key was the window's.

import { button, element, facts, line, pill } from "./parts.js";
import {
  closeOnEscape, dialog, drawWindow, hintBar, keepKeyboardOn, listName, modifiersOf, windowHead,
} from "./window.js";

/**
 * What stands before a row's name, or null for a row at the left edge. A row
 * under another stands one step in from that row's name. A row of the tree keeps
 * the column of fold marks, mark or not, so every name of one level starts in
 * one column - and a click on the mark folds, while a click on the rest of the
 * row chooses.
 */
function rowLead(spec, at, on) {
  if (spec.child) {
    return element("span", "lead indent");
  }
  if (!spec.tree && spec.fold === null) {
    return null;
  }
  const column = element("span", "lead folds");
  // The row that adds to the list: a plus where a pack has its fold mark.
  if (spec.kind === "own-packs") {
    column.classList.add("adds");
    column.append(element("span", "plus"));
  }
  if (spec.fold !== null) {
    column.append(element("span", spec.fold ? "chevron" : "chevron closed"));
    column.addEventListener("click", (event) => {
      event.stopPropagation();
      on("find-toggle", at);
    });
  }
  return column;
}

/** The colour of a row's pill: a risk before the value the next press sends. */
function badgeTone(badge) {
  if (badge.risky) {
    return "risk";
  }
  return badge.current ? "accent" : undefined;
}

/** The row's name, with the pills and the shortcut after it. */
function rowName(spec, current) {
  const named = element("div", "row line");
  named.append(line(spec.kind === "heading" ? "small muted grow" : "name grow", spec.title));
  if (spec.current) {
    named.append(pill({ text: current, tone: "accent" }));
  }
  if (spec.badge) {
    named.append(pill({ text: spec.badge.text, tone: badgeTone(spec.badge) }));
  }
  if (spec.key) {
    named.append(element("span", "mono small key", spec.key));
  }
  return named;
}

/** The lines under the row's name: what it types or is for, and where it is from. */
function rowLines(spec) {
  const lines = [];
  if (spec.kind === "value" && spec.detail) {
    const types = line("mono preview line", spec.detail);
    types.dir = "ltr";
    lines.push(types);
  } else if (["pack", "limit", "own-packs"].includes(spec.kind) && spec.detail) {
    lines.push(element("div", "small wrap line", spec.detail));
  }
  if (spec.aside) {
    lines.push(line("small muted line", spec.aside));
  }
  return lines;
}

/**
 * One row of the list. A pack is its name over what it is for, read whole,
 * and so is the row of the length limit, over the limit it offers.
 * A value is its name over what it types: the panel is narrower than the
 * program's window, so what a value types has a line of its own, as it does
 * in the band of the next value, and so has the pack it was found in.
 */
function findRow(spec, at, find, on, id) {
  // The kind is the row's data, not a class: the fold of the recent values
  // would otherwise take the look of the panel's fold buttons.
  const heading = spec.kind === "heading";
  const kinds = ["pick", heading ? "heading" : "", spec.selected ? "selected" : "",
    spec.enabled ? "" : "disabled"];
  const row = element("div", kinds.filter(Boolean).join(" "));
  row.id = id;
  row.dataset.kind = spec.kind;
  row.setAttribute("role", heading ? "presentation" : "option");
  if (!heading) {
    row.setAttribute("aria-selected", spec.selected ? "true" : "false");
  }
  if (!spec.enabled && !heading) {
    row.setAttribute("aria-disabled", "true");
  }
  if (spec.fold !== null) {
    row.setAttribute("aria-expanded", spec.fold ? "true" : "false");
  }
  const lead = rowLead(spec, at, on);
  row.append(...(lead ? [lead] : []), rowName(spec, find.current), ...rowLines(spec));
  if (spec.enabled && !heading) {
    row.addEventListener("click", () => on("find-click", at));
  }
  return row;
}

/** The line the query is typed into, holding the keyboard. */
function queryLine(find, on, list, selected) {
  const query = element("div", "query");
  query.tabIndex = 0;
  query.dataset.does = "find-key";
  query.dataset.value = "";
  query.setAttribute("role", "combobox");
  query.setAttribute("aria-label", find.prompt);
  query.setAttribute("aria-expanded", "true");
  query.setAttribute("aria-controls", list);
  if (selected) {
    query.setAttribute("aria-activedescendant", selected);
  }
  // No tooltip, as the program's query field has none: the text is the
  // tester's own, shown at its end where the next letter lands, and Edge
  // shows a tooltip on keyboard focus too, over the counter under the line
  // (`OBS-276`).
  // An empty line without the keyboard says how to give it the keyboard:
  // Firefox opens its sidebar on the window and leaves the keyboard in the
  // page. The style sheet shows it, so it follows the keyboard by itself.
  const typed = element("span", "typed", find.query);
  typed.dataset.wake = find.wake;
  query.append(typed, element("span", "caret"));
  query.addEventListener("keydown", (event) => {
    // A key that composes a character with the next one is the system's.
    if (event.isComposing) {
      return;
    }
    if (on("find-key", { key: event.key, modifiers: modifiersOf(event) }) === true) {
      event.preventDefault();
    }
  });
  return query;
}

function finder(find, on) {
  const list = listName("nkb-find");
  const rowId = (at) => list + "-" + at;
  const selected = find.rows.findIndex((row) => row.selected);
  const made = dialog(find.heading);
  const head = windowHead(find.heading, find.close, "find-close", () => on("find-close"));
  // The button of the pack folder window stands before the close button, as
  // the program's stands in the head of its value window.
  head.insertBefore(button(find.folder, on), head.lastChild);

  // A visible label above the line, not a placeholder in it: a placeholder
  // goes with the first letter, and with it the only words saying what the
  // line searches.
  const search = element("section", "band");
  const query = queryLine(find, on, list, selected >= 0 ? rowId(selected) : "");
  search.append(element("div", "small", find.prompt), query, facts("small muted", find.summary));

  const rows = element("div", "find-list");
  rows.id = list;
  rows.setAttribute("role", "listbox");
  rows.setAttribute("aria-label", find.heading);
  if (find.rows.length) {
    rows.append(...find.rows.map((row, at) => findRow(row, at, find, on, rowId(at))));
  } else {
    // An empty list says why: empty and silent looks the same as failed.
    rows.append(element("div", "body empty", find.empty));
  }

  const hints = hintBar(find.hints);

  keepKeyboardOn(made, () => query);
  closeOnEscape(made, () => on("find-close"));
  made.append(head, search, rows, hints);
  return made;
}

/**
 * Draws "Find a value" in place of the panel. The keyboard is the query line's,
 * unless the tester moved it to a button.
 */
export function renderFind(root, find, on, kept) {
  drawWindow(root, finder(find, on), kept, { list: ".find-list", first: ".query" });
}
