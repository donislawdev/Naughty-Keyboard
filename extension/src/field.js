// The field adapter: finds the field the tester is typing into, types a value
// into it in place of all it holds, and reads back what the field kept.
//
// Plain DOM and nothing of the extension. The content script hands it the
// document, the text and the module, and the tests hand it the same on a page
// of their own, so what they measure is what runs in the tester's browser.
//
// What it reads is a closed list: extension/build.py refuses to build an
// extension whose scripts in a page name anything not on that list. A list of
// names cannot tell one field from another, so the contents of a password
// field are kept out by typeInto(), which never asks a password field for its
// value, and the tests on pages catch a read.

"use strict";

(() => {
  // Inputs the browser types into the way it types what the tester pastes.
  const TYPED_INPUTS = new Set(["text", "search", "email", "url", "tel", "password", "number"]);

  // Inputs that take a value of their own kind - a date, a colour, a position -
  // which the browser does not type into: an edit there changes nothing
  // (measured in both browsers, stage 0 of the extension). The value goes in
  // the way a page's own code puts it there.
  const SET_INPUTS = new Set(["date", "time", "datetime-local", "month", "week", "color", "range"]);

  /** Whether `element` is one of `names`. Told apart by tag, not `instanceof`:
   *  an element of a frame was made by the frame's window. */
  function isOne(element, ...names) {
    return names.includes(element?.localName);
  }

  /** The document inside a frame, or nothing when the frame is of another
   *  origin and the page cannot see in. */
  function frameDocument(frame) {
    try {
      return frame.contentDocument;
    } catch {
      return null;
    }
  }

  /** Where a frame comes from: its origin, never its address. */
  function originOf(frame) {
    try {
      return new URL(frame.src).origin;
    } catch {
      return "null";
    }
  }

  /** The element that makes a page editable: the field, when the focus is
   *  inside a rich text editor. A field is never wider than this, and never
   *  wider than the body: a document in design mode makes its head editable
   *  too. */
  function editingHost(element) {
    let host = element;
    while (host.localName !== "body" && host.parentElement?.isContentEditable) {
      host = host.parentElement;
    }
    return host;
  }

  /** What the element is, as a field, or why text cannot go into it. */
  function described(element) {
    if (!element) {
      return { refused: "no-field" };
    }
    if (isOne(element, "input", "textarea")) {
      const type = isOne(element, "textarea") ? "textarea" : element.type;
      const how = type === "textarea" || TYPED_INPUTS.has(type) ? "type"
        : SET_INPUTS.has(type) ? "set" : null;
      if (!how) {
        return { refused: "not-text", kind: type };
      }
      if (element.disabled) {
        return { refused: "disabled", kind: type };
      }
      if (element.readOnly) {
        return { refused: "read-only", kind: type };
      }
      return { element, kind: type, how, password: type === "password" };
    }
    if (isOne(element, "select")) {
      return { refused: "not-text", kind: "select" };
    }
    // An editor that is not a form field - a page made editable, a rich text
    // editor - says so itself.
    if (element.isContentEditable) {
      return { element: editingHost(element), kind: "editable", how: "type", password: false };
    }
    return { refused: "no-field" };
  }

  /**
   * The field with the focus, followed into frames of the page's own origin and
   * into shadow roots, or why there is none to type into. Followed from the
   * top rather than asked where the focus is: after a click in the extension's
   * panel the page has no focus, and the field it had is still its active
   * element. `shadowRootOf` sees into a shadow root, closed ones too where the
   * browser lets the extension.
   */
  function find(document, shadowRootOf) {
    let element = document.activeElement;
    for (;;) {
      if (isOne(element, "iframe", "frame")) {
        const inner = frameDocument(element);
        if (!inner) {
          return { refused: "other-origin-frame", origin: originOf(element) };
        }
        element = inner.activeElement;
        continue;
      }
      const root = element ? shadowRootOf(element) : null;
      if (!root?.activeElement) {
        return described(element);
      }
      element = root.activeElement;
    }
  }

  /** Makes the field's whole content the selection, and nothing outside it. */
  function selectAll(field) {
    if (field.kind === "editable") {
      const root = field.element.getRootNode();
      const selection = root.getSelection?.() ?? field.element.ownerDocument.getSelection();
      selection.selectAllChildren(field.element);
    } else {
      field.element.select();
    }
  }

  /**
   * Types `text` in place of all the field holds, as one edit: the page hears
   * it as input, and the tester takes it back with one undo. Says whether the
   * field heard the edit as input. What the field kept is the verdict's to say:
   * a page whose code puts the old text back heard the edit all the same. A
   * page that cancels `beforeinput` did not stop the edit in Chrome 158 or
   * Firefox 161 (2026-12-02).
   */
  function put(field, text) {
    const element = field.element;
    if (field.how === "set") {
      element.value = text;
      // Made by the page's own window, so it is an event of the page's world
      // whichever world this script runs in.
      const PageEvent = element.ownerDocument.defaultView.Event;
      element.dispatchEvent(new PageEvent("input", { bubbles: true }));
      element.dispatchEvent(new PageEvent("change", { bubbles: true }));
      return true;
    }
    let heard = false;
    const listen = () => {
      heard = true;
    };
    element.addEventListener("input", listen, true);
    try {
      selectAll(field);
      element.ownerDocument.execCommand("insertText", false, text);
    } finally {
      element.removeEventListener("input", listen, true);
    }
    return heard;
  }

  /** The limits a form field declares, only those it does. */
  function limitsOf(element) {
    const limits = {};
    if (element.maxLength >= 0) {
      limits.maxLength = element.maxLength;
    }
    if (element.minLength >= 0) {
      limits.minLength = element.minLength;
    }
    if (element.pattern) {
      limits.pattern = element.pattern;
    }
    if (element.min) {
      limits.min = element.min;
    }
    if (element.max) {
      limits.max = element.max;
    }
    if (element.step) {
      limits.step = element.step;
    }
    if (element.required) {
      limits.required = true;
    }
    if (element.inputMode) {
      limits.inputMode = element.inputMode;
    }
    if (element.autocomplete) {
      limits.autocomplete = element.autocomplete;
    }
    return limits;
  }

  /** The browser's own checks that fail on what the field holds. */
  function failedChecks(element) {
    const validity = element.validity;
    const failed = [];
    if (validity.valueMissing) failed.push("valueMissing");
    if (validity.typeMismatch) failed.push("typeMismatch");
    if (validity.patternMismatch) failed.push("patternMismatch");
    if (validity.tooLong) failed.push("tooLong");
    if (validity.tooShort) failed.push("tooShort");
    if (validity.rangeUnderflow) failed.push("rangeUnderflow");
    if (validity.rangeOverflow) failed.push("rangeOverflow");
    if (validity.stepMismatch) failed.push("stepMismatch");
    if (validity.badInput) failed.push("badInput");
    if (validity.customError) failed.push("customError");
    return failed;
  }

  /** A text as the UTF-16 code units it is made of. */
  function units(text) {
    return Uint16Array.from({ length: text.length }, (_, at) => text.charCodeAt(at));
  }

  /**
   * Types `text` into a field `find` gave and says what the field kept: the
   * verdict of the module `nkb` on what it holds, what the page declares about
   * the field and what the browser's own checks say of the value.
   */
  function typeInto(field, text, nkb) {
    const element = field.element;
    if (!element.isConnected) {
      return { refused: "gone", kind: field.kind };
    }
    const heard = put(field, text);
    const outcome = { kind: field.kind, how: field.how, heard };
    const form = field.kind !== "editable";
    if (form) {
      outcome.limits = limitsOf(element);
      outcome.failed = failedChecks(element);
      outcome.message = element.validationMessage;
    }
    if (field.password) {
      outcome.verdict = "unread";
      return outcome;
    }
    const value = form ? element.value : element.innerText;
    const verdict = JSON.parse(nkb.field_verdict(units(text), units(value), outcome.limits?.maxLength));
    return Object.assign(outcome, verdict);
  }

  globalThis.nkbFieldAdapter = Object.freeze({ find, typeInto });
})();
