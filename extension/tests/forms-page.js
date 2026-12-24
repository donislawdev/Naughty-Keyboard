// The code of the page extension/tests/forms.py runs the form adapter on. It
// builds one form at a time, of the kinds pages have - with fields no person
// sees, a field that sends the form as the person types, one the page takes
// away, one in a shadow root or a frame - runs a check over it the way the
// extension's script in a page does (formStart, formFill and formEnd in
// content.js), and says what every field held before, after, and once put back.

"use strict";

let nkb = null;

const byId = (id) => document.getElementById(id);
const stage = byId("stage");

// The getter and setter of an input's value as the browser defines them, for
// the reads of this page that must not count as the adapter's.
const nativeValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value");

// What the page of the case running now counted.
let seen = null;
// The fields the case watches, by the name it gives them.
let watched = null;

const EVENTS = ["focus", "focusin", "input", "change", "blur", "focusout"];

/** Watches `element` as `name`: what it holds, and what it hears. */
function watch(name, element) {
  watched.set(name, element);
  seen.heard[name] = [];
  for (const kind of EVENTS) {
    element.addEventListener(kind, () => seen.heard[name].push(kind));
  }
}

function watchAll(root) {
  for (const element of root.querySelectorAll("input, textarea, select, [contenteditable]")) {
    if (element.id) {
      watch(element.id, element);
    }
  }
}

/** What each watched field holds, read the way the page reads it. */
function holds() {
  const held = {};
  for (const [name, element] of watched) {
    if (element.localName === "input") {
      held[name] = nativeValue.get.call(element);
    } else {
      held[name] = element.value ?? element.innerText;
    }
  }
  return held;
}

/** Counts how often the page's code hears `form` being sent, and keeps it from
 *  leaving the page. */
function countsSending(form) {
  form.addEventListener("submit", (event) => {
    seen.submits += 1;
    event.preventDefault();
  });
}

function sets(id, value) {
  byId(id).value = value;
}

// One field of each kind a form has, those of another form beside it, and what
// no person fills in.
const WHOLE = `
<form id="form">
<p><label>Name <input id="name" name="name" value="Anna"></label></p>
<p><label>E-mail <input id="mail" type="email" value="anna@example.com"></label></p>
<p><label>Code <input id="code" maxlength="5"></label></p>
<p><label>Quantity <input id="count" type="number" min="1" max="100" value="3"></label></p>
<p><label>Day <input id="day" type="date" value="2026-12-24"></label></p>
<p><label>Notes <textarea id="notes"></textarea></label></p>
<p><label>Password <input id="secret" type="password"></label></p>
<p><label>Short <input id="long" maxlength="3"></label></p>
<input id="token" type="hidden" value="token">
<p style="display: none"><input id="trap" value=""></p>
<p><input id="far" style="position: absolute; left: -9999px" value=""></p>
<fieldset disabled><input id="off" value="off"></fieldset>
<p><input id="fixed" readonly value="fixed"></p>
<p><select id="country"><option>PL</option><option>US</option></select></p>
<p><input id="agree" type="checkbox"></p>
<p><input id="attachment" type="file"></p>
<p><input id="tint" type="color"></p>
<p><button id="send">Send</button></p>
</form>
<p><label>Outside <input id="outside" form="form" value="outside"></label></p>
<p><input id="search" value="search"></p>
<form><input id="other" value="other"></form>`;

const EDITORS = `
<form id="form"><p><input id="first" value="first"></p>
<div id="empty" contenteditable="true" style="min-height: 2em"></div>
<div id="written" contenteditable="true">a <b>letter</b></div></form>`;

const LOOSE = `
<div><p><input id="one" value="one"></p><p><textarea id="two">two</textarea></p>
<div id="empty" contenteditable="true" style="min-height: 2em"></div></div>`;

const TWO = `
<form id="form"><p><input id="first" value="first"></p><p><input id="second" value="second"></p>
<p><input id="third" value="third"></p></form>`;

/** Builds the page of a case: `scene.html`, then what `scene.made` adds. The
 *  focus goes to what `made` gives, or to the first field. */
function build(scene) {
  stage.innerHTML = scene.html ?? "";
  const focus = scene.made?.();
  watchAll(stage);
  for (const form of stage.querySelectorAll("form")) {
    countsSending(form);
  }
  return focus;
}

const SCENES = {
  whole: {
    html: WHOLE,
    made() {
      // More than its own limit, as a page may keep it, and lines.
      sets("long", "longer than its limit");
      sets("notes", "one\ntwo");
      sets("secret", "kept out");
      Object.defineProperty(byId("secret"), "value", {
        get() {
          seen.reads += 1;
          return nativeValue.get.call(this);
        },
        set(text) {
          nativeValue.set.call(this, text);
        },
      });
    },
  },
  // A page that sends its form as the person types, the way a search does.
  sends: {
    html: TWO,
    made() {
      byId("first").addEventListener("input", () => byId("form").requestSubmit());
    },
  },
  editors: { html: EDITORS },
  loose: { html: LOOSE },
  // Each field a component of its own, in a shadow root, and one in a frame,
  // beside a frame of another origin: all of one form.
  nested: {
    made() {
      const form = document.createElement("form");
      form.innerHTML = "<p><input id='plain' value='plain'></p><div></div>"
        + "<iframe title='same'></iframe><iframe title='other'></iframe>";
      stage.append(form);
      const inside = form.querySelector("div").attachShadow({ mode: "open" });
      inside.innerHTML = "<p><input value='shadow'></p>";
      watch("shadow", inside.querySelector("input"));
      const frames = form.querySelectorAll("iframe");
      const page = frames[0].contentDocument;
      page.body.innerHTML = "<p><input value='frame'></p>";
      watch("frame", page.querySelector("input"));
      frames[1].src = "http://localhost:" + location.port + "/frame.html";
      seen.wait = new Promise((done) => frames[1].addEventListener("load", done, { once: true }));
      return watched.get("shadow");
    },
  },
  // A page that takes a field away as another is filled in, and changes one a
  // moment later.
  moves: {
    html: TWO,
    made() {
      byId("first").addEventListener("input", () => {
        byId("second").remove();
        setTimeout(() => sets("third", "by the page"), 50);
      }, { once: true });
    },
  },
  // A field a page keeps in upper case: what it held cannot go back.
  upper: {
    html: TWO,
    made() {
      byId("second").addEventListener("input", (event) => {
        event.target.value = event.target.value.toUpperCase();
      });
    },
  },
  many: {
    made() {
      const form = document.createElement("form");
      form.innerHTML = "<p><input value='kept'></p>".repeat(130);
      stage.append(form);
    },
  },
  empty: { html: "<form id='form'><p><select id='country'><option>PL</option></select></p></form>" },
};

/** One check of the form with the focus, `mode` as the panel asks for it, after
 *  the check `previous`: what the module says of it, and when the script let go
 *  of the form. */
async function checkOnce(mode, previous) {
  const found = nkbFormAdapter.formCheck(document, (element) => element.shadowRoot);
  const at = ["http://127.0.0.1/form", "Test 1", found.scope, found.left];
  const check = new nkb.FormCheck(["", previous], mode, at, 20811, found.fields);
  const count = check.count();
  for (let place = 0; place < count; place += 1) {
    check.fill(place);
  }
  await new Promise((done) => {
    setTimeout(done, 150);
  });
  for (let place = 0; place < count; place += 1) {
    check.read_again(place, 150);
  }
  const text = check.end(found.end());
  check.free();
  const model = JSON.parse(nkb.form_model(text, [], [], ["chromium", "linux", "en"], []));
  return { text, count, scope: found.scope, left: found.left, said: model.said.map((said) => said.text),
    rows: model.rows.map((row) => [row.field, row.pill?.text ?? ""]) };
}

/**
 * The case `name`: its form built, `checks` checks of it one after another -
 * where that is none, one started and left there - then everything put back - or, where `typed` says, with the tester typing
 * that into the first field before the last check. As JSON text: the driver
 * cannot hand over a lone surrogate in a string.
 */
async function runForm(name, checks, typed) {
  seen = { heard: {}, submits: 0, reads: 0, wait: null };
  watched = new Map();
  const focus = build(SCENES[name]) ?? stage.querySelector("input, select");
  await seen.wait;
  const before = holds();
  focus.focus();
  const active = document.activeElement;
  const answer = { before, checks: [] };
  if (checks === 0) {
    // The extension gave the page up before it answered: nothing is typed.
    nkbFormAdapter.formCheck(document, (element) => element.shadowRoot);
  }
  let previous = "";
  for (let at = 0; at < checks; at += 1) {
    if (typed !== null && at === checks - 1) {
      focus.value = typed;
    }
    seen.heard = Object.fromEntries(Object.keys(seen.heard).map((each) => [each, []]));
    const done = await checkOnce("next", previous);
    previous = done.text;
    delete done.text;
    answer.checks.push({ ...done, holds: holds(), heard: structuredClone(seen.heard) });
  }
  answer.focusBack = document.activeElement === active;
  answer.submits = seen.submits;
  answer.reads = seen.reads;
  answer.back = nkbFormAdapter.putBack(document, (element) => element.shadowRoot);
  answer.after = holds();
  answer.backAgain = nkbFormAdapter.putBack(document, (element) => element.shadowRoot);
  // The page sends its form as before once the check is over.
  const form = byId("form");
  form?.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
  answer.sentAfter = seen.submits - answer.submits;
  answer.beside = byId("control").value;
  return JSON.stringify(answer);
}

/** Waits for the module. */
async function ready() {
  await wasm_bindgen({ module_or_path: "nkb_web_bg.wasm" });
  nkb = wasm_bindgen;
  return true;
}
