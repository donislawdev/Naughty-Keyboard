// "Check the form", drawn in place of the panel.
//
// One test value goes into every field of the form the tester is in, and the
// window lists what each field kept. Before the first check it says what will
// happen. The module writes every word (`form/window.rs` in crates/nkb-web).
//
// Only the head and the actions at the foot stand still. What the check came to
// scrolls with its rows, so a panel a few rows tall still shows them.

import { button, element, facts, line, pill, pills, sample } from "./parts.js";
import { closeOnEscape, dialog, drawWindow, hintBar, windowHead } from "./window.js";

/**
 * An action of the window. One that cannot be taken now keeps the keyboard:
 * while a check runs all of them are off for a moment, and the one the tester
 * pressed is the one the next press of Enter means.
 */
function action(spec, primary, on) {
  const off = spec.enabled === false;
  const made = button({ ...spec, enabled: true, primary }, off ? () => {} : on);
  if (off) {
    made.setAttribute("aria-disabled", "true");
  }
  return made;
}

/** What the check does, or what the last one came to, above the fields. */
function summary(form) {
  const made = element("section", "band");
  form.lead.forEach((said, at) => made.append(element("div", at === 0 ? "body" : "small", said)));
  if (form.page) {
    made.append(facts("small", form.page));
  }
  if (form.counts.length) {
    made.append(pills(form.counts));
  }
  for (const said of form.said) {
    made.append(element("div", said.tone ? "said " + said.tone : "small", said.text));
  }
  return made;
}

/**
 * One field: what the page calls it and what it kept in one line, so a long
 * form reads down its right edge, then the value it got and what there is to
 * say of it.
 */
function fieldRow(row) {
  const made = element("section", "band");
  made.setAttribute("role", "listitem");
  const head = element("div", "row");
  head.append(line("name grow", row.field), ...(row.pill ? [pill(row.pill)] : []));
  made.append(head);
  if (row.marks.length) {
    made.append(pills(row.marks));
  }
  made.append(facts("small", row.value), sample(row.preview));
  for (const fact of row.facts) {
    made.append(facts("small", fact));
  }
  if (row.sentence) {
    made.append(element("div", "body", row.sentence));
  }
  for (const note of [...row.notes, row.page]) {
    if (note) {
      made.append(element("div", "small", note));
    }
  }
  return made;
}

function formWindow(form, on) {
  const made = dialog(form.heading);
  const close = () => on("form-close");
  const list = element("div", "find-list form-list");
  list.append(summary(form));
  if (form.rows.length) {
    const heading = element("div", "band");
    const row = element("div", "row");
    row.append(element("div", "small grow", form.fields), ...(form.copy ? [button(form.copy, on)] : []));
    heading.append(row);
    const rows = element("div", "form-rows");
    rows.setAttribute("role", "list");
    rows.setAttribute("aria-label", form.fields);
    rows.append(...form.rows.map(fieldRow));
    list.append(heading, rows);
  }
  // The main action stands in the corner, as in every window of the panel.
  const actions = form.buttons.map((spec, at) => action(spec, at === 0, on)).reverse();
  const foot = hintBar([], ...actions);
  foot.querySelector(".hint-keys").append(element("span", "", form.live));
  closeOnEscape(made, close);
  made.append(windowHead(form.heading, form.close, "form-close", close), list, foot);
  return made;
}

/**
 * Draws the window in place of the panel. The keyboard is the main action's,
 * unless another button had it.
 */
export function renderForm(root, form, on, kept) {
  drawWindow(root, formWindow(form, on), kept, { list: ".form-list", first: "button.primary" });
}
