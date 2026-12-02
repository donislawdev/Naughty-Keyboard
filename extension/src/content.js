// Runs in the tab where the tester pressed one of the extension's shortcuts, in
// the extension's own world beside the page: the page cannot see or call it.
// Put here by the background after the press, never by a rule that matches
// pages, so it is in no page the tester did not press a shortcut in.
//
// It finds the field the tester is typing into and types a value into it the
// way the browser types what the tester pastes: one edit, which the page hears
// as input and the tester can undo with one Ctrl+Z (measured in both browsers
// on 2026-12-02, stage 0 of the extension).

"use strict";

(() => {
  const ext = globalThis.browser ?? globalThis.chrome;

  // The module's file, which the manifest lets this script read. It is part of
  // the extension, so reading it reaches no further than the extension itself.
  const MODULE_FILE = "nkb_web_bg.wasm";

  // A day of the calendar in milliseconds: the module counts days in UTC from
  // 1970-01-01, as the program does.
  const DAY_MS = 86400000;

  // The fields text can be typed into. An input of any other type takes a
  // value of its own kind (a date, a colour, a number) or none.
  const TEXT_INPUTS = new Set(["text", "search", "email", "url", "tel", "password"]);

  let module = null;

  /** The module, compiled once per page. */
  function loadModule() {
    module ??= fetch(ext.runtime.getURL(MODULE_FILE))
      .then((response) => response.arrayBuffer())
      .then((bytes) => wasm_bindgen({ module_or_path: bytes }))
      .then(() => wasm_bindgen);
    return module;
  }

  /**
   * The element with the focus, followed into frames of the page's own origin
   * and into open shadow roots. Followed from the top rather than asked where
   * the focus is: after a click in the extension's panel the page has no focus,
   * and the field it had is still its active element.
   */
  //
  // Elements are told apart by their tag, not with `instanceof`: an element in
  // a frame was made by the frame's window, whose classes are not this one's.
  function focusedElement() {
    let element = document.activeElement;
    for (;;) {
      if (element?.localName === "iframe" || element?.localName === "frame") {
        let inner = null;
        try {
          inner = element.contentDocument;
        } catch {
          inner = null;
        }
        if (!inner) {
          return { frame: element };
        }
        element = inner.activeElement;
      } else if (element?.shadowRoot?.activeElement) {
        element = element.shadowRoot.activeElement;
      } else {
        return { element };
      }
    }
  }

  /** Why text cannot go into this element, or nothing when it can. */
  function refusal(element) {
    if (!element) {
      return "no-field";
    }
    if (element.localName === "input" && !TEXT_INPUTS.has(element.type)) {
      return "not-text";
    }
    if (element.localName === "input" || element.localName === "textarea") {
      return element.disabled || element.readOnly ? "read-only" : null;
    }
    // An editor that is not a form field - a page made editable, a rich text
    // editor - says so itself.
    return element.isContentEditable ? null : "no-field";
  }

  /** Types `text` where the caret is, replacing the selection. */
  function typeInto(element, text) {
    const typed = element.ownerDocument.execCommand("insertText", false, text);
    return typed ? { typed: true } : { refused: "not-typed" };
  }

  async function typeFirstValue() {
    const found = focusedElement();
    if (found.frame) {
      return { refused: "other-origin-frame" };
    }
    const why = refusal(found.element);
    if (why) {
      return { refused: why };
    }
    let nkb;
    try {
      nkb = await loadModule();
    } catch (error) {
      module = null;
      return { refused: "module", detail: String(error?.message ?? error) };
    }
    const [pack] = nkb.built_in_pack_ids();
    const text = nkb.built_in_value_text(pack, 0, Math.floor(Date.now() / DAY_MS));
    if (text === undefined) {
      return { refused: "no-value" };
    }
    return typeInto(found.element, text);
  }

  globalThis.nkbField = Object.freeze({ typeFirstValue });
})();
