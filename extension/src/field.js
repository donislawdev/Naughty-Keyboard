// The field adapter: finds the field the tester is typing into, types a value
// into it - in place of all it holds, or where its cursor is - and reads back
// what the field holds, what the page declares about it and what the
// browser's own checks say. Before the value goes in it reads what names the
// field - its label, its id and name - and the style that changes its letters.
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
// field are kept out by fieldObject, which never asks a password field for its
// value, and the tests on pages catch a read.
//
// The other fields of the form are the form adapter's (form.js), which finds
// them only when the tester asks to check the form and types into each through
// the same object made here.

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

  /** How a control of this type takes text: typed, set whole, or not at all. */
  function howWritten(type) {
    if (type === "textarea" || TYPED_INPUTS.has(type)) {
      return "type";
    }
    return SET_INPUTS.has(type) ? "set" : null;
  }

  /** What the element is, as a field, or why text cannot go into it. */
  function described(element) {
    if (!element) {
      return { refused: "no-field" };
    }
    if (isOne(element, "input", "textarea")) {
      const type = isOne(element, "textarea") ? "textarea" : element.type;
      const how = howWritten(type);
      if (!how) {
        return { refused: "not-text", kind: type };
      }
      // Asked of the style, not of the attribute: a fieldset disables the
      // fields inside it, and only this says so.
      if (element.matches(":disabled")) {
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
   * The element with the focus, followed into frames of the page's own origin
   * and into shadow roots - as `element` - or the frame of another origin that
   * holds it. Followed from the top rather than asked where the focus is:
   * after a click in the extension's panel the page has no focus, and the
   * field it had is still its active element. `shadowRootOf` sees into a
   * shadow root, closed ones too where the browser lets the extension.
   */
  function innermost(document, shadowRootOf) {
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
        return { element };
      }
      element = root.activeElement;
    }
  }

  /** The field with the focus, or why there is none to type into. */
  function find(document, shadowRootOf) {
    const focused = innermost(document, shadowRootOf);
    return focused.refused ? focused : described(focused.element);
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

  // Elements whose text is what a field holds or code, never a label: left
  // out of every label, as is every editable element, so a label never
  // carries what a field holds.
  const NOT_LABEL = new Set(["input", "textarea", "select", "option", "script", "style"]);

  // Elements a line of text runs on through: "Last <b>na</b>me" is one word.
  // Every other element is a break, as a block or a <br> is on screen. The
  // tag says it without asking the page's style, which would cost a layout.
  const INLINE = new Set([
    "a", "abbr", "b", "bdi", "bdo", "cite", "code", "data", "dfn", "em", "i", "kbd",
    "label", "mark", "q", "s", "samp", "small", "span", "strong", "sub", "sup", "time",
    "u", "var",
  ]);

  // How much text a label is read to, and how many nodes it is looked for in.
  // The block and the panel show 120 characters of it, and a page that points
  // its label at the whole page gets no more read than that.
  const LABEL_TEXT = 200;
  const LABEL_NODES = 500;
  // How many of the ids in aria-labelledby are looked up.
  const LABEL_IDS = 20;

  /**
   * The text of `elements`, without the text of any field inside them, read
   * to LABEL_TEXT characters at most, white space made single spaces. A text
   * node is read to a few times that and an element to its first LABEL_NODES
   * children, so a node of megabytes or of a million children costs no more.
   */
  function labelText(elements) {
    let text = "";
    let nodes = 0;
    // The nodes still to read, the next one last, and " " where a break goes.
    const waiting = [...elements].reverse();
    while (waiting.length > 0 && text.length < LABEL_TEXT && nodes < LABEL_NODES) {
      const node = waiting.pop();
      if (node === " ") {
        text += node;
        continue;
      }
      nodes += 1;
      // 3 is a text node, 1 an element.
      if (node.nodeType === 3) {
        text = (text + node.nodeValue.slice(0, 4 * LABEL_TEXT)).replace(/\s+/g, " ");
      } else if (node.nodeType === 1 && !NOT_LABEL.has(node.localName) && !node.isContentEditable) {
        const children = node.childNodes;
        const inline = INLINE.has(node.localName);
        if (!inline) {
          waiting.push(" ");
        }
        for (let at = Math.min(children.length, LABEL_NODES) - 1; at >= 0; at -= 1) {
          waiting.push(children.item(at));
        }
        if (!inline) {
          waiting.push(" ");
        }
      }
    }
    return text.replace(/\s+/g, " ").trim().slice(0, LABEL_TEXT);
  }

  /** An attribute's text as a label: its start, white space made single spaces. */
  function attributeText(text) {
    return (text ?? "").slice(0, 4 * LABEL_TEXT).replace(/\s+/g, " ").trim();
  }

  /**
   * The elements the attribute `name` of `element` points at by id: at most
   * LABEL_IDS of them, looked up in the element's own document or shadow
   * root, the element itself left out.
   */
  function pointedBy(element, name) {
    const root = element.getRootNode();
    return (element.getAttribute(name) ?? "")
      .trim()
      .split(/\s+/, LABEL_IDS)
      .filter((id) => id !== "")
      .map((id) => root.getElementById?.(id))
      .filter((found) => found && found !== element);
  }

  /**
   * What the page says of the field `element` now, the way assistive
   * technology reads it to the person typing: its aria-invalid, and the text
   * of the elements its aria-errormessage and aria-describedby point at, read
   * as a label is, so the text of a field among them is never read. Behind
   * methods named as in crates/nkb-web/src/answer.rs, each read only when the
   * module asks.
   */
  function answerOf(element) {
    return {
      invalid() {
        return attributeText(element.getAttribute("aria-invalid"));
      },
      error() {
        return labelText(pointedBy(element, "aria-errormessage"));
      },
      described() {
        return labelText(pointedBy(element, "aria-describedby"));
      },
    };
  }

  /**
   * What names the field to a person, the first that says something: the
   * elements its aria-labelledby points at, its aria-label, its label
   * elements, its placeholder - the order assistive technology reads them in.
   */
  function labelOf(field) {
    const element = field.element;
    const pointed = pointedBy(element, "aria-labelledby");
    const form = field.kind !== "editable";
    const candidates = [
      () => labelText(pointed),
      () => attributeText(element.getAttribute("aria-label")),
      () => (form ? labelText(element.labels ?? []) : ""),
      () => (form ? attributeText(element.placeholder) : ""),
    ];
    for (const candidate of candidates) {
      const label = candidate().slice(0, LABEL_TEXT);
      if (label !== "") {
        return label;
      }
    }
    return "";
  }

  /** The style the page gives the field's letters: `uppercase`, `none`. */
  function transformOf(element) {
    return element.ownerDocument.defaultView.getComputedStyle(element).textTransform ?? "";
  }

  /** A text as the UTF-16 code units it is made of. */
  function units(text) {
    return Uint16Array.from({ length: text.length }, (_, at) => text.charCodeAt(at));
  }

  /**
   * A field as the module asks for it: found with `look`, which gives what
   * `described` does, typed into with `type`, which takes what `put` does, and
   * read after - each method named as in crates/nkb-web/src/field.rs. A
   * password field is never read: `held` and `held_before` give nothing for
   * one.
   */
  function fieldObject(look, type) {
    let field = null;
    let before;
    // The element the value went into, once it has.
    let into;
    const form = () => field.kind !== "editable";
    return {
      find() {
        field = look();
        return field.refused ?? "";
      },
      detail() {
        return field?.origin ?? field?.kind ?? "";
      },
      put(text, replace) {
        // What the field held before a value goes in at the cursor tells the
        // value apart from the text around it.
        before = !replace && field.how === "type" && !field.password ? textOf(field) : undefined;
        into = field.element;
        return type(field, text, replace);
      },
      put_into() {
        return into;
      },
      answer() {
        return answerOf(field.element);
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
      tag() {
        return field.element.localName;
      },
      label() {
        return labelOf(field);
      },
      id() {
        return field.element.id;
      },
      name() {
        return field.element.getAttribute("name") ?? "";
      },
      transform() {
        return transformOf(field.element);
      },
    };
  }

  /** The field with the focus of the page `document`, for a press. */
  function pageField(document, shadowRootOf) {
    return fieldObject(() => find(document, shadowRootOf), put);
  }

  globalThis.nkbFieldAdapter = Object.freeze({
    pageField, answerOf, fieldObject, innermost, described, put, textOf, howWritten, isOne,
    frameDocument, editingHost,
  });
})();
