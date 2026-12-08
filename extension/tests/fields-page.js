// The code of the page extension/tests/fields.py runs the field adapter on.
// It plays the pages the adapter meets - a field that drops keys, one that
// takes out letters as they arrive, one that refuses every edit, one that
// keeps three units, one that a framework keeps in upper case - and runs one
// case at a time: puts the old text back, gives a field the focus and puts its
// cursor where the case says, has the module type into the adapter's field the
// way a press does (type_into in crates/nkb-web) and says what the field holds
// after.

"use strict";

let nkb = null;
let passwordReads = 0;

const byId = (id) => document.getElementById(id);

// The getter and setter of an input's value as the browser defines them, for
// the reads of this page that must not count as the adapter's.
const nativeValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value");

// The password field counts every read of its value: the adapter must make
// none. A page could do the same to learn what an extension reads.
Object.defineProperty(byId("password"), "value", {
  get() {
    passwordReads += 1;
    return nativeValue.get.call(this);
  },
  set(text) {
    nativeValue.set.call(this, text);
  },
});

byId("keys").addEventListener("keydown", (event) => {
  if (event.key.length === 1 && !/[0-9]/.test(event.key)) {
    event.preventDefault();
  }
});
byId("digits").addEventListener("input", (event) => {
  event.target.value = event.target.value.replace(/[^0-9]/g, "");
});
byId("refuses").addEventListener("beforeinput", (event) => event.preventDefault());
byId("slices").addEventListener("input", (event) => {
  event.target.value = event.target.value.slice(0, 3);
});

// A field a framework keeps: what it shows is the state, and the state is
// what arrived, in upper case.
let upperState = "";
byId("upper").addEventListener("input", (event) => {
  upperState = event.target.value.toUpperCase();
  event.target.value = upperState;
});

// Pages that answer the person typing: a field marked invalid (aria-invalid)
// with its error message beside it (aria-errormessage) where it holds anything
// but letters - checked at once, after a pause in the typing, or when the
// focus leaves the field.
const LETTERS_ONLY = "Use letters only.";
const PAUSE_MS = 200;

function checkLetters(field) {
  const wrong = !/^[A-Za-z]*$/.test(nativeValue.get.call(field));
  field.setAttribute("aria-invalid", String(wrong));
  byId(field.id + "-error").textContent = wrong ? LETTERS_ONLY : "";
}
byId("at-once").addEventListener("input", (event) => checkLetters(event.target));
let pause = null;
byId("paused").addEventListener("input", (event) => {
  clearTimeout(pause);
  pause = setTimeout(() => checkLetters(event.target), PAUSE_MS);
});
byId("on-leave").addEventListener("blur", (event) => checkLetters(event.target));

// A frame of another origin: the same server under another name.
const otherLoaded = new Promise((done) => byId("other").addEventListener("load", done, { once: true }));
byId("other").src = "http://localhost:" + location.port + "/frame.html";

function shadowWith(hostId, mode, markup) {
  const root = byId(hostId).attachShadow({ mode });
  root.innerHTML = markup;
  return root;
}
const openRoot = shadowWith("open-host", "open", "<input>");
const openEditorRoot = shadowWith("open-editor-host", "open", "<div contenteditable='true'>old</div>");
const closedRoot = shadowWith("closed-host", "closed", "<input>");

// Labels a page could point a field at to make the adapter read without end:
// a text of a megabyte, and a hundred thousand elements before any text.
byId("huge-text-label").textContent = "x".repeat(1000000);
byId("many-children-label").append(
  ...Array.from({ length: 100000 }, () => document.createElement("i")), "kept out");

const EDITABLE = "old <b>text</b>";
const EDITOR = "<p>first <span id='inner' tabindex='0'>inner</span></p><p>second</p>";

function formField(element) {
  return {
    element,
    reset(old) {
      nativeValue.set.call(element, old);
    },
    holds: () => nativeValue.get.call(element),
  };
}

/** A field a page checks: each case starts with it valid and nothing said. */
function checkedField(element) {
  return {
    element,
    reset(old) {
      nativeValue.set.call(element, old);
      element.setAttribute("aria-invalid", "false");
      byId(element.id + "-error").textContent = "";
    },
    holds: () => nativeValue.get.call(element),
  };
}

function areaField(element) {
  return {
    element,
    reset(old) {
      element.value = old;
    },
    holds: () => element.value,
  };
}

function editableField(element, host, markup) {
  return {
    element,
    reset() {
      host.innerHTML = markup;
    },
    holds: () => host.innerText,
  };
}

const targets = {
  text: () => formField(byId("text")),
  area: () => areaField(byId("area")),
  five: () => formField(byId("five")),
  three: () => formField(byId("three")),
  four: () => formField(byId("four")),
  "area-three": () => areaField(byId("area-three")),
  number: () => formField(byId("number")),
  date: () => formField(byId("date")),
  email: () => formField(byId("email")),
  password: () => formField(byId("password")),
  "read-only": () => ({ element: byId("read-only"), reset() {}, holds: () => byId("read-only").value }),
  check: () => ({ element: byId("check"), reset() {}, holds: () => String(byId("check").checked) }),
  choice: () => ({ element: byId("choice"), reset() {}, holds: () => byId("choice").value }),
  keys: () => formField(byId("keys")),
  digits: () => formField(byId("digits")),
  refuses: () => formField(byId("refuses")),
  slices: () => formField(byId("slices")),
  upper: () => formField(byId("upper")),
  pattern: () => formField(byId("pattern")),
  labelled: () => formField(byId("labelled")),
  "aria-named": () => formField(byId("aria-named")),
  pointed: () => formField(byId("pointed")),
  placeheld: () => formField(byId("placeheld")),
  styled: () => formField(byId("styled")),
  notes: () => editableField(byId("notes"), byId("notes"), "kept out"),
  "huge-text": () => formField(byId("huge-text")),
  hint: () => formField(byId("hint")),
  "at-once": () => checkedField(byId("at-once")),
  paused: () => checkedField(byId("paused")),
  "on-leave": () => checkedField(byId("on-leave")),
  stale: () => formField(byId("stale")),
  spelling: () => formField(byId("spelling")),
  card: () => formField(byId("card")),
  "many-children": () => formField(byId("many-children")),
  editable: () => editableField(byId("editable"), byId("editable"), EDITABLE),
  inner: () => {
    const field = editableField(null, byId("editor"), EDITOR);
    const reset = field.reset;
    field.reset = () => {
      reset();
      field.element = byId("inner");
    };
    return field;
  },
  frame: () => formField(byId("frame").contentDocument.getElementById("inner-field")),
  other: () => ({ element: byId("other"), reset() {}, holds: () => "" }),
  // A document in design mode, whose head is editable too: the field is its
  // body, and the head keeps its title.
  design: () => {
    const inside = byId("design").contentDocument;
    return {
      element: byId("design"),
      reset() {
        inside.body.innerHTML = "<p>old</p>";
      },
      holds: () => inside.title + "|" + inside.body.innerText,
    };
  },
  "open-shadow": () => formField(openRoot.querySelector("input")),
  "open-shadow-editor": () => {
    const editor = openEditorRoot.querySelector("div");
    return editableField(editor, editor, "old");
  },
  "closed-shadow": () => formField(closedRoot.querySelector("input")),
  nothing: () => ({ element: null, reset() {}, holds: () => "" }),
};

/** Waits for the module and for the frames. */
async function ready() {
  await wasm_bindgen({ module_or_path: "nkb_web_bg.wasm" });
  nkb = wasm_bindgen;
  await otherLoaded;
  for (const frame of [byId("frame"), byId("design")]) {
    if (frame.contentDocument?.readyState !== "complete" || !frame.contentDocument.body) {
      await new Promise((done) => frame.addEventListener("load", done, { once: true }));
    }
  }
  byId("design").contentDocument.designMode = "on";
  return true;
}

/** What the field named `name` holds now, read the way the page reads it. */
function holdsOf(name) {
  return targets[name]().holds();
}

/**
 * One case: `old` back in the field named `name`, the focus on it, its cursor
 * at `at` where a case gives one, `text` typed the `way` a press types it -
 * `replace` or `insert`. Says what the module answered, what the field held
 * before and holds after, how often the password field was read and what the
 * text beside the editor says - as JSON text, which writes a lone surrogate as
 * an escape: the driver cannot hand one over in a string.
 */
function run(name, text, old, way = "replace", at = null) {
  return JSON.stringify(runCase(name, text, old, way, at));
}

/**
 * What the page says of the field named `name` `wait` milliseconds after
 * `text` went in where it held "old" - after the focus left it where `leave`
 * says so - read by the adapter's answerOf, as JSON text: the reads the
 * background asks for after a press and when the report block is copied.
 */
async function later(name, text, wait, leave) {
  runCase(name, text, "old", "replace", null);
  const element = targets[name]().element;
  if (leave) {
    element.blur();
  }
  await new Promise((done) => setTimeout(done, wait));
  const answer = nkbFieldAdapter.answerOf(element);
  return JSON.stringify({
    invalid: answer.invalid(),
    error: answer.error(),
    described: answer.described(),
    reads: passwordReads,
  });
}

function runCase(name, text, old, way, at) {
  const target = targets[name]();
  target.reset(old);
  const before = target.holds();
  document.activeElement?.blur();
  target.element?.focus();
  if (at !== null) {
    target.element.setSelectionRange(at, at);
  }
  passwordReads = 0;
  const field = nkbFieldAdapter.pageField(document, (element) => element.shadowRoot);
  const outcome = JSON.parse(nkb.type_into(field, text, way));
  return {
    outcome,
    before,
    holds: target.holds(),
    reads: passwordReads,
    beside: byId("beside").textContent,
  };
}
