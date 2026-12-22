// What the panel and the windows drawn over it are made of: elements, lines that
// say what they cut, buttons, pills and folds. No part knows what it is for.

/** An element with a class and, when given, a text. */
export function element(tag, className, text) {
  const made = document.createElement(tag);
  if (className) {
    made.className = className;
  }
  if (text !== undefined) {
    made.textContent = text;
  }
  return made;
}

/**
 * A line that is cut at the end where it is too long, with the whole of it in
 * a tooltip - every cut text says what it cut (the owner's point 5,
 * 2026-11-16).
 */
export function line(className, text) {
  const made = element("div", "cut " + className, text);
  made.title = text;
  return made;
}

export function button(spec, on) {
  const kinds = ["button", spec.primary ? "primary" : "", spec.arrow ?? ""];
  const made = element("button", kinds.filter(Boolean).join(" "), spec.done || spec.label);
  made.type = "button";
  made.dataset.does = spec.does;
  made.dataset.value = spec.value ?? "";
  if (spec.action) {
    made.title = spec.action;
  }
  // An arrow's word is only the number of the value it steps to, so its
  // name is what a click does (`UX-GUI-103`).
  if (spec.arrow && spec.action) {
    made.setAttribute("aria-label", spec.action);
  }
  if (spec.enabled === false) {
    made.disabled = true;
  }
  made.addEventListener("click", () => on(spec.does, spec.value));
  return made;
}

export function pill(spec) {
  return element("span", spec.tone ? "pill " + spec.tone : "pill", spec.text);
}

export function pills(list) {
  const row = element("div", "pills");
  row.append(...list.map(pill));
  return row;
}

/**
 * The value itself, monospaced on its own ground, stand-ins marked. Left to
 * right whatever it starts with, as the program shows it, so that a cut
 * always takes its end and never its start.
 */
export function sample(pieces) {
  const made = element("div", "sample");
  made.dir = "ltr";
  for (const piece of pieces) {
    made.append(element("span", piece.mark ? "mark" : "", piece.text));
  }
  made.title = pieces.map((piece) => piece.text).join("");
  return made;
}

/** A heading that folds what stands under it, and what else is on its row. */
export function fold(spec, on, ...beside) {
  const row = element("div", "row");
  const opener = element("button", "fold", spec.label);
  opener.type = "button";
  opener.dataset.does = spec.does;
  opener.dataset.value = "";
  opener.title = spec.action;
  opener.setAttribute("aria-expanded", spec.open ? "true" : "false");
  opener.addEventListener("click", () => on(spec.does));
  row.append(opener, element("div", "grow"), ...beside);
  return row;
}

/** A line of facts that wraps rather than cut: a page's address, the counts. */
export function facts(className, text) {
  return element("div", "wrap " + className, text);
}

/**
 * What had the keyboard before a drawing, found again in `root` by what it does:
 * `kept` is what it hands on, or null where the keyboard was elsewhere.
 */
export function foundAgain(root, kept) {
  return kept && [...root.querySelectorAll("[data-does]")].find(
    (made) => made.dataset.does === kept[0] && made.dataset.value === kept[1]);
}
