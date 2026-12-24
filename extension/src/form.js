// The form adapter: finds the fields of the form the tester is in, types into
// each the way a person fills a form in - into the field, out of it again -
// keeps the page from sending the form meanwhile, and puts back what the fields
// held before.
//
// Runs only when the tester asks to check the form, in the panel. Then, and
// only then, the extension reads fields other than the one the tester is typing
// into: those of the same form, or the visible fields of the page where the
// tester is in no form. A password field is typed into and never read. What
// the fields held stays in this script until it is put back or the page goes
// away. It is handed to nothing else.
//
// Plain DOM, like the field adapter (field.js), whose object each field is
// typed into and read through. extension/build.py holds the closed list of
// what both may name in a page.

"use strict";

(() => {
  const adapter = globalThis.nkbFieldAdapter;

  // How many fields one check types into. The ones past it are counted and
  // said, never passed over in silence.
  const MOST_FIELDS = 100;

  // How long the page is kept from sending the form after the last field. The
  // check lets go of it at its end. This is for a check that never got there,
  // because the browser ended the extension under it: a page must not be left
  // with a form that does not send.
  const HELD_MS = 15000;

  // Inputs that are no field to fill in: a button, or a value a person never
  // sees.
  const NO_FIELD = new Set(["hidden", "submit", "button", "reset", "image"]);
  // Inputs a person picks in rather than types into.
  const PICKED = new Set(["checkbox", "radio"]);
  // Inputs no value of the catalogue is written for.
  const NO_VALUE = new Set(["color", "range", "month", "week"]);

  /** The element that holds the tree `element` is in: the host of its shadow
   *  root, the frame of its document, or nothing at the top of the page. */
  function holderOf(element) {
    const root = element.getRootNode();
    return root.host ?? root.defaultView?.frameElement ?? null;
  }

  /** The form `element` is in, looked for through shadow roots and frames, or
   *  nothing. A control knows its own form, also one it stands outside of
   *  (the attribute `form`). */
  function formOf(element) {
    for (let at = element; at; at = holderOf(at)) {
      const form = adapter.isOne(at, "form") ? at : at.form ?? at.closest("form");
      if (form) {
        return form;
      }
    }
    return null;
  }

  /** Whether `element` is the whole of an editor that is no form field. */
  function isEditor(element) {
    const marked = adapter.isOne(element, "body") || element.getAttribute("contenteditable") !== null;
    return marked && element.isContentEditable && adapter.editingHost(element) === element;
  }

  /** Whether a person can see `element`: a field kept out of sight is a trap
   *  for robots, a value of the page's own, or a step not reached yet. */
  function visible(element) {
    if (!element.checkVisibility({ opacityProperty: true, visibilityProperty: true })) {
      return false;
    }
    const box = element.getBoundingClientRect();
    const view = element.ownerDocument.defaultView;
    return box.width > 1 && box.height > 1
      && box.right + view.scrollX > 0 && box.bottom + view.scrollY > 0;
  }

  /** Hands every element of `document` to `visit`, in the order of the page,
   *  with those in its shadow roots and in the frames `visit` answers yes for. */
  function walk(document, shadowRootOf, visit) {
    // 1 shows elements alone.
    const waiting = [document.createTreeWalker(document, 1)];
    while (waiting.length > 0) {
      const element = waiting.at(-1).nextNode();
      if (!element) {
        waiting.pop();
        continue;
      }
      const enter = visit(element);
      const inner = adapter.isOne(element, "iframe", "frame")
        ? enter && adapter.frameDocument(element) : shadowRootOf(element);
      if (inner) {
        waiting.push((inner.ownerDocument ?? inner).createTreeWalker(inner, 1));
      }
    }
  }

  /** Why the field `element` is left as it is, in the module's word, or
   *  nothing where a value goes into it. */
  function leftAlone(element) {
    if (!visible(element)) {
      return "hidden";
    }
    if (adapter.isOne(element, "select") || PICKED.has(element.type)) {
      return "picked";
    }
    if (element.type === "file") {
      return "file";
    }
    if (NO_VALUE.has(element.type)) {
      return "no-value";
    }
    return adapter.described(element).refused ?? "";
  }

  /** Why the editor `element` is left as it is, or nothing. One that stands in
   *  no form is as often a document, and what is written in one could not be
   *  put back as it was: only its text is typed, not its look. */
  function editorLeftAlone(element, form) {
    if (!visible(element)) {
      return "hidden";
    }
    return form && element.innerText.trim() === "" ? "" : "editor";
  }

  /**
   * The fields of the form the focus is in - or, where it is in none, of the
   * whole page - in the order of the page: `fields`, those a value goes into,
   * `left`, how many are left as they are by each reason, and `scope`, which of
   * the two it was.
   */
  function fieldsOf(document, shadowRootOf) {
    const focused = adapter.innermost(document, shadowRootOf).element;
    const form = focused ? formOf(focused) : null;
    const found = { fields: [], left: new Map(), scope: form ? "form" : "page", focused };
    const leave = (why) => found.left.set(why, (found.left.get(why) ?? 0) + 1);
    const take = (element, why) => {
      if (why !== "") {
        leave(why);
      } else if (found.fields.length < MOST_FIELDS) {
        found.fields.push(element);
      } else {
        leave("more");
      }
    };
    walk(document, shadowRootOf, (element) => {
      if (adapter.isOne(element, "iframe", "frame")) {
        // A frame no one sees holds nothing a person fills in.
        const seen = visible(element);
        if (seen && !adapter.frameDocument(element) && (!form || formOf(element) === form)) {
          leave("frame");
        }
        return seen;
      }
      if (adapter.isOne(element, "input", "textarea", "select")) {
        if (!NO_FIELD.has(element.type) && (!form || formOf(element) === form)) {
          take(element, leftAlone(element));
        }
      } else if (isEditor(element) && (!form || formOf(element) === form)) {
        take(element, editorLeftAlone(element, form));
      }
      return true;
    });
    return found;
  }

  /** The field `element` when its turn comes, as `described` gives it: gone,
   *  where the page took it away or out of sight since the check began. */
  function stillThere(element) {
    if (!element.isConnected || !element.ownerDocument.defaultView || !visible(element)) {
      return { refused: "gone" };
    }
    return adapter.described(element);
  }

  /**
   * Goes into the field, does `typing` and leaves it, so the page hears what it
   * hears from a person filling the form in: a page answers as often when the
   * focus leaves a field as while its value goes in.
   *
   * After a click in the panel the page has no focus, and moving it inside the
   * page then tells the page nothing: Chrome gives no focus and no blur,
   * Firefox no change either (measured 2026-12-24 in Chrome 159 and Firefox
   * 162, tools/sondy/rozszerzenie/formularz.py). So what the page did not hear
   * is sent to it, and only that: a change sent up front came twice in Firefox.
   */
  function visiting(field, typing) {
    const element = field.element;
    const view = element.ownerDocument.defaultView;
    const heard = new Set();
    const listen = (event) => heard.add(event.type);
    const kinds = ["focus", "blur", "change"];
    kinds.forEach((kind) => element.addEventListener(kind, listen, true));
    // Made by the page's own window, as in `put`.
    const moved = (kind, spread) => {
      if (!heard.has(kind)) {
        element.dispatchEvent(new view.FocusEvent(kind));
        element.dispatchEvent(new view.FocusEvent(spread, { bubbles: true }));
      }
    };
    try {
      element.focus({ preventScroll: true });
      moved("focus", "focusin");
      const answer = typing();
      element.blur();
      moved("blur", "focusout");
      if (field.kind !== "editable" && !heard.has("change")) {
        element.dispatchEvent(new view.Event("change", { bubbles: true }));
      }
      return answer;
    } finally {
      kinds.forEach((kind) => element.removeEventListener(kind, listen, true));
    }
  }

  /** `put` of the field adapter, into the field and out of it again. */
  function visitAndPut(field, text, replace) {
    return visiting(field, () => adapter.put(field, text, replace));
  }

  /** Where the page hears the form of `element` being sent: the window of its
   *  document, or the shadow root it is in, which that event never leaves. */
  function hearsSending(element) {
    const root = element.getRootNode();
    return root.defaultView ?? root;
  }

  /**
   * Keeps the page from sending the form `elements` are in, until `release`:
   * the event is stopped before the page hears it, and counted. A page that
   * sends its data without that event - `form.submit()`, a request of its own -
   * is not stopped, and the panel says so.
   */
  function sendingHeld(elements) {
    const places = new Set(elements.map(hearsSending));
    const held = { stopped: 0, at: performance.now() };
    const listen = (event) => {
      if (performance.now() - held.at > HELD_MS) {
        held.release();
        return;
      }
      event.preventDefault();
      event.stopImmediatePropagation();
      held.stopped += 1;
    };
    held.release = () => {
      places.forEach((place) => place.removeEventListener("submit", listen, true));
    };
    places.forEach((place) => place.addEventListener("submit", listen, true));
    return held;
  }

  /** Gives the focus back to the element that had it. */
  function focusBack(element) {
    if (element?.isConnected && !adapter.isOne(element, "body")) {
      element.focus({ preventScroll: true });
    }
  }

  // What each field held before the first check since it was last put back,
  // with what the last check left in it. Never of a password field.
  const before = new Map();

  /** Keeps what `field` holds, for `putBack` - unless it still holds what a
   *  check left there: then what is kept already is the tester's. */
  function keep(field) {
    if (field.password) {
      return;
    }
    const holds = adapter.textOf(field);
    const kept = before.get(field.element);
    if (!kept || kept.left !== holds) {
      before.set(field.element, { text: holds, left: holds });
    }
  }

  /** Notes what the check left in `element`. */
  function leaves(element) {
    const kept = before.get(element);
    const field = kept ? adapter.described(element) : null;
    if (field && !field.refused) {
      kept.left = adapter.textOf(field);
    }
  }

  /**
   * One check of the form the focus is in: its fields, each as the module asks
   * for it (`fieldObject` in field.js), found when its turn comes, and what
   * the module needs to say of the check itself.
   */
  function formCheck(document, shadowRootOf) {
    const found = fieldsOf(document, shadowRootOf);
    // Held from the first value on: a page that answered too late, after the
    // extension gave the check up, sends its form as ever.
    let held = null;
    const typing = (field, text, replace) => {
      held ??= sendingHeld(found.fields);
      held.at = performance.now();
      keep(field);
      const took = visitAndPut(field, text, replace);
      leaves(field.element);
      return took;
    };
    return {
      scope: found.scope,
      left: [...found.left].flat().join(" "),
      fields: found.fields.map(
        (element) => adapter.fieldObject(() => stillThere(element), typing)),
      /** Lets the page send its form again and gives the focus back: how many
       *  times the page tried to send it. */
      end() {
        held?.release();
        found.fields.forEach(leaves);
        focusBack(found.focused);
        return held?.stopped ?? 0;
      },
    };
  }

  /** Types `text` back into `field`. Says whether the field holds it now. */
  function backInto(field, text) {
    visitAndPut(field, text, true);
    if (field.kind === "editable") {
      // Only an empty one was typed into, and Firefox leaves a line break in an
      // editor emptied again.
      return adapter.textOf(field).trim() === text.trim();
    }
    if (adapter.textOf(field) !== text) {
      // Longer than its own limit, or changed by the page as it arrived: set
      // whole, the way the page's own code put it there.
      adapter.put({ ...field, how: "set" }, text, true);
    }
    return adapter.textOf(field) === text;
  }

  /**
   * Puts back what each field held before it was checked, the way the values
   * went in: how many hold it again, how many hold something else, because
   * the page changed it, and how many are gone from the page.
   */
  function putBack(document, shadowRootOf) {
    const focused = adapter.innermost(document, shadowRootOf).element;
    const held = sendingHeld([...before.keys()].filter((element) => element.isConnected));
    const done = { back: 0, changed: 0, gone: 0 };
    try {
      for (const [element, kept] of before) {
        const field = stillThere(element);
        if (field.refused) {
          done.gone += 1;
        } else if (backInto(field, kept.text)) {
          done.back += 1;
        } else {
          done.changed += 1;
        }
      }
    } finally {
      held.release();
      before.clear();
      focusBack(focused);
    }
    return done;
  }

  globalThis.nkbFormAdapter = Object.freeze({ formCheck, putBack });
})();
