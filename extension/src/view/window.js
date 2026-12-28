// What the windows drawn in place of the panel share: the dialog itself, its
// head and the keys at its foot, the keyboard kept where it can be used, and a
// drawing that leaves the list where it was scrolled to.
//
// "Find a value", the generators, the pack folder, Tools and About are
// windows of the program drawn in the panel, and "Check the form" is one of
// the extension's own, one at a time.

import { element, foundAgain, line } from "./parts.js";

/**
 * An empty window under its heading, as the screen reader names it. It takes
 * the keyboard from a click on no button of it, so Escape closes it after one.
 */
export function dialog(heading) {
  const made = element("div", "finder");
  made.tabIndex = -1;
  made.setAttribute("role", "dialog");
  made.setAttribute("aria-label", heading);
  return made;
}

/**
 * The head of a window drawn over the panel: its heading, and the button
 * that closes it, which hands on `does`.
 */
export function windowHead(heading, closeLabel, does, onClose) {
  const head = element("header", "chrome row");
  const close = element("button", "button close");
  close.type = "button";
  close.dataset.does = does;
  close.dataset.value = "";
  close.title = closeLabel;
  close.setAttribute("aria-label", closeLabel);
  close.addEventListener("click", onClose);
  head.append(line("title grow", heading), close);
  return head;
}

/** The keys a window takes, at its foot, and what stands beside them. */
export function hintBar(hints, ...beside) {
  const bar = element("footer", "hints");
  const keys = element("div", "hint-keys");
  for (const hint of hints) {
    const pair = element("span", "hint");
    pair.append(element("span", "mono key", hint.key), element("span", "", hint.does));
    keys.append(pair);
  }
  bar.append(keys, ...beside);
  return bar;
}

// Where a list stands in the document, so the line that holds the keyboard can
// name the list and its selected row: a number of its own at every drawing,
// because the gallery draws many panels on one page.
let drawings = 0;

/** The name of a list just drawn, `kind` and the number of its drawing. */
export function listName(kind) {
  drawings += 1;
  return kind + "-" + drawings;
}

/** The modifiers the browser reports held, in the module's words. */
export function modifiersOf(event) {
  return [
    ...(event.ctrlKey ? ["control"] : []),
    ...(event.altKey ? ["alt"] : []),
    ...(event.metaKey ? ["meta"] : []),
  ];
}

/**
 * Escape closes `made` from anywhere in it but a line that holds the keyboard,
 * which hands Escape to the module with every other key. It closes as the close
 * button does, so the keyboard goes back to what opened the window also where
 * no button had it.
 */
export function closeOnEscape(made, close) {
  made.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !event.target.closest(".query")) {
      event.preventDefault();
      made.querySelector(".button.close").focus({ preventScroll: true });
      close();
    }
  });
}

/**
 * A click on `made` anywhere but a button, a row or a line that holds the
 * keyboard leaves the keyboard on the line `holder()` gives, as a click on the
 * program's window does: there is nothing else in it to type into. A text a
 * tester may select to copy, the facts and the characters of the Tools window,
 * hears the click as the browser means it.
 */
export function keepKeyboardOn(made, holder) {
  made.addEventListener("mousedown", (event) => {
    if (!event.target.closest("button, .pick, .query, .facts, .characters")) {
      event.preventDefault();
      holder()?.focus({ preventScroll: true });
    }
  });
}

/**
 * The smallest move of the list that shows the whole of `row`: up to its top
 * when it is above the view, down to its bottom when below - the program's
 * list does the same, because a selection the tester cannot see is lost.
 */
function reveal(list, row) {
  if (!row) {
    return;
  }
  if (row.offsetTop < list.scrollTop) {
    list.scrollTop = row.offsetTop;
  } else if (row.offsetTop + row.offsetHeight > list.scrollTop + list.clientHeight) {
    list.scrollTop = row.offsetTop + row.offsetHeight - list.clientHeight;
  }
}

/**
 * Says `text` to a screen reader as it changes, in a line beside `root` that no
 * one sees. The line is there from the first drawing and no drawing takes it
 * away, because a reader says what changes in a line it knows, not a line drawn
 * anew.
 */
export function announce(root, text) {
  let spoken = root.nextElementSibling;
  if (!spoken?.classList.contains("spoken")) {
    spoken = element("div", "spoken");
    spoken.setAttribute("role", "status");
    root.after(spoken);
  }
  if (spoken.textContent !== text) {
    spoken.textContent = text;
  }
}

/**
 * Draws `made` in place of what `root` held: its list, `list`, keeps where it was
 * scrolled to with the selected row in view, and the keyboard stays on what had
 * it, or goes to `first`.
 */
export function drawWindow(root, made, kept, { list, first }) {
  const scrolled = root.querySelector(list)?.scrollTop ?? 0;
  root.replaceChildren(made);
  const drawn = root.querySelector(list);
  drawn.scrollTop = scrolled;
  reveal(drawn, drawn.querySelector(".pick.selected"));
  (foundAgain(root, kept) ?? root.querySelector(first)).focus({ preventScroll: true });
}
