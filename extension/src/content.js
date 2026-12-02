// Runs in the tab where the tester pressed one of the extension's shortcuts, in
// the extension's own world beside the page: the page cannot see or call it.
// Put here by the background after the press, never by a rule that matches
// pages, so it is in no page the tester did not press a shortcut in.
//
// It loads the module, picks the value and hands both to the field adapter
// (field.js), which finds the field, types the value in and reads back what
// the field kept.

"use strict";

(() => {
  const ext = globalThis.browser ?? globalThis.chrome;
  const adapter = globalThis.nkbFieldAdapter;

  // The module's file, which the manifest lets this script read. It is part of
  // the extension, so reading it reaches no further than the extension itself.
  const MODULE_FILE = "nkb_web_bg.wasm";

  // A day of the calendar in milliseconds: the module counts days in UTC from
  // 1970-01-01, as the program does.
  const DAY_MS = 86400000;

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
   * The shadow root of an element, closed or open. An extension may see into a
   * closed one, which a page's own code cannot: Chrome through `dom`, Firefox
   * through a property only content scripts have.
   */
  function shadowRootOf(element) {
    return ext.dom?.openOrClosedShadowRoot?.(element) ?? element.openOrClosedShadowRoot ?? element.shadowRoot;
  }

  async function typeFirstValue() {
    const field = adapter.find(document, shadowRootOf);
    if (field.refused) {
      return field;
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
    return adapter.typeInto(field, text, nkb);
  }

  globalThis.nkbField = Object.freeze({ typeFirstValue });
})();
