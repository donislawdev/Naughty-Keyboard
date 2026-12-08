// Runs in the tab where the tester pressed one of the extension's shortcuts, in
// the extension's own world beside the page: the page cannot see or call it.
// Put here by the background after the press, never by a rule that matches
// pages, so it is in no page the tester did not press a shortcut in.
//
// It holds the press of a shortcut that types: the module's press, run once
// over the field with the focus through the field adapter (field.js), and the
// press of "Find a value", which reads the length limit that field declares and
// nothing it holds. It keeps nothing: the background hands it what the
// extension keeps and stores what comes back.

"use strict";

(() => {
  const ext = globalThis.browser ?? globalThis.chrome;
  const adapter = globalThis.nkbFieldAdapter;

  // The module's file, which the manifest lets this script read. It is part of
  // the extension, so reading it reaches no further than the extension itself.
  const MODULE_FILE = "nkb_web_bg.wasm";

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

  /**
   * One press of the shortcut `action` on this page: the session the module's
   * press leaves, or the word of why the module did not load. `settings` and
   * `session` are the texts the background keeps, `page` the page's address as
   * the background read it from the tab, `browser` the browser's name and
   * version as the background read them, `today` the day in UTC from 1970.
   */
  async function press(settings, session, action, page, browser, today) {
    let nkb;
    try {
      nkb = await loadModule();
    } catch (error) {
      module = null;
      return { refused: "module", detail: String(error?.message ?? error) };
    }
    const field = adapter.pageField(document, shadowRootOf);
    return { session: nkb.press(settings, session, action, field, page, browser, today) };
  }

  /**
   * The press of "Find a value" on this page: the text the window opens with,
   * offering the length limit the field with the focus declares. Empty where
   * the module did not load: the window then opens as it does anywhere.
   */
  async function findOpening() {
    try {
      const nkb = await loadModule();
      return nkb.find_opened_on(adapter.pageField(document, shadowRootOf));
    } catch {
      module = null;
      return "";
    }
  }

  globalThis.nkbField = Object.freeze({ press, findOpening });
})();
