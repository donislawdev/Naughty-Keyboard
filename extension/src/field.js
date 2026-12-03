// The field adapter: finds the field the tester is typing into, types a value
// into it - in place of all it holds, or where its cursor is - and reads back
// what the field holds, what the page declares about it and what the
// browser's own checks say.
//
// Plain DOM and nothing of the extension. The press of the module reaches the
// field through an object made here (pageField), with the methods the
// module's field asks for (crates/nkb-web/src/field.rs). The content script
// hands that object to the press, and the tests hand the same object to the
// module on a page of their own, so what they measure is what runs in the
// tester's browser.
//
// What it reads is a closed list: extension/build.py refuses to build an
// extension whose scripts in a page name anything not on that list. A list of
// names cannot tell one field from another, so the contents of a password
// field are kept out by pageField, which never asks a password field for its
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
   * Types `text` as one edit, in place of all the field holds when `replace`,
   * and otherwise where its cursor is, over what is selected there - the way
   * typing goes in. The page hears it as input, and the tester takes it back
   * with one undo. Says whether the field heard the edit as input. What the
   * field kept is the verdict's to say: a page whose code puts the old text
   * back heard the edit all the same. A page that cancels `beforeinput` did
   * not stop the edit in Chrome 158 or Firefox 161 (2026-12-02).
   *
   * A field of a kind the browser does not type into takes the value whole,
   * the way a page's own code sets it: it has no cursor to type at.
   */
  function put(field, text, replace) {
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
      if (replace) {
        selectAll(field);
      }
      element.ownerDocument.execCommand("insertText", false, text);
    } finally {
      element.removeEventListener("input", listen, true);
    }
    return heard;
  }

  /** What the field holds: the value of a form field, the text of an editor. */
  function textOf(field) {
    return field.kind === "editable" ? field.element.innerText : field.element.value;
  }

  /**
   * What a form field declares by the attribute `name` of the module's list
   * (DECLARATIONS in crates/nkb-web/src/field.rs), as the page wrote it, or
   * nothing where it declares none.
   */
  function declared(element, name) {
    switch (name) {
      case "maxlength":
        return element.maxLength >= 0 ? String(element.maxLength) : undefined;
      case "minlength":
        return element.minLength >= 0 ? String(element.minLength) : undefined;
      case "pattern":
        return element.pattern || undefined;
      case "min":
        return element.min || undefined;
      case "max":
        return element.max || undefined;
      case "step":
        return element.step || undefined;
      case "required":
        return element.required ? "" : undefined;
      case "inputmode":
        return element.inputMode || undefined;
      case "autocomplete":
        return element.autocomplete || undefined;
      default:
        return undefined;
    }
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
   * The field of the page `document`, as the module's press asks for it: found
   * with `find`, typed into with `put`, and read once after - each method named
   * as in crates/nkb-web/src/field.rs. A password field is never read: `held`
   * and `held_before` give nothing for one.
   */
  function pageField(document, shadowRootOf) {
    let field = null;
    let before;
    const form = () => field.kind !== "editable";
    return {
      find() {
        field = find(document, shadowRootOf);
        return field.refused ?? "";
      },
      detail() {
        return field?.origin ?? field?.kind ?? "";
      },
      put(text, replace) {
        // What the field held before a value goes in at the cursor tells the
        // value apart from the text around it.
        before = !replace && field.how === "type" && !field.password ? textOf(field) : undefined;
        return put(field, text, replace);
      },
      kind() {
        return field.kind;
      },
      was_set() {
        return field.how === "set";
      },
      held() {
        return field.password ? undefined : units(textOf(field));
      },
      held_before() {
        return before === undefined ? undefined : units(before);
      },
      declared(name) {
        return form() ? declared(field.element, name) : undefined;
      },
      failed() {
        return form() ? failedChecks(field.element).join(" ") : "";
      },
      message() {
        return form() ? field.element.validationMessage : "";
      },
    };
  }

  globalThis.nkbFieldAdapter = Object.freeze({ pageField });
})();
