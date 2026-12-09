// The code of the page extension/tests/browser.py presses the shortcut on. It
// gives the focus to the field a press is for and says what each field holds,
// a field in a frame and one behind a closed shadow root too, which only the
// extension can see into. It also counts the events the date field hears,
// which the extension sends from its own world.

"use strict";

const byId = (id) => document.getElementById(id);

const closedRoot = byId("closed").attachShadow({ mode: "closed" });
closedRoot.innerHTML = "<input>";

const dateHeard = [];
for (const type of ["input", "change"]) {
  byId("date").addEventListener(type, () => dateHeard.push(type));
}

// Two fields the page checks the way pages answer the person typing - when
// the focus leaves the field, and after a pause in the typing - and marks
// invalid whatever they hold, with an error message beside them.
function marked(field, message) {
  field.setAttribute("aria-invalid", "true");
  byId(field.id + "-error").textContent = message;
}
byId("on-leave").addEventListener("blur", (event) => marked(event.target, "Checked on leaving."));
let pause = null;
byId("paused").addEventListener("input", (event) => {
  clearTimeout(pause);
  pause = setTimeout(() => marked(event.target, "Checked after a pause."), 200);
});

const fields = {
  control: () => byId("control"),
  field: () => byId("field"),
  five: () => byId("five"),
  "read-only": () => byId("read-only"),
  date: () => byId("date"),
  "on-leave": () => byId("on-leave"),
  paused: () => byId("paused"),
  frame: () => byId("frame").contentDocument.getElementById("inner"),
  closed: () => closedRoot.querySelector("input"),
};

/** Gives the field named `name` the focus. */
function focusOn(name) {
  fields[name]().focus();
}

/** What the field named `name` holds. */
function holds(name) {
  return fields[name]().value;
}

/** Empties the field named `name`, so that what a press types is all it holds. */
function empty(name) {
  fields[name]().value = "";
}

/** The events the date field heard, in order. */
function heardOnDate() {
  return dateHeard.slice();
}
