// Runs in the tab where the tester pressed one of the extension's shortcuts, in
// the extension's own world beside the page: the page cannot see or call it.
// Put here by the background after the press, never by a rule that matches
// pages, so it is in no page the tester did not press a shortcut in.
//
// It holds the press of a shortcut that types: the module's press, run once
// over the field with the focus through the field adapter (field.js), and the
// press of "Find a value", which reads the rule that field declares - its
// length, its numbers or its days - and nothing it holds. It also runs the
// check of a whole form, which the tester asks for in the panel, over the
// fields the form adapter finds (form.js). It keeps nothing outside the page:
// the background hands it what the extension keeps and stores what comes back.

"use strict";

(() => {
  const ext = globalThis.browser ?? globalThis.chrome;
  const adapter = globalThis.nkbFieldAdapter;

  // The module's file, which the manifest lets this script read. It is part of
  // the extension, so reading it reaches no further than the extension itself.
  const MODULE_FILE = "nkb_web_bg.wasm";

  let module = null;

  // The field the last value typed on this page went into - kept weakly, so a
  // field the page removes is not held - with the session that press left,
  // when it went in, and whether the tester has typed into it since: then
  // what it holds is no longer the value, and what the page says is not about
  // it. Only typing the browser marks as the person's own counts.
  let last = null;

  /** Forgets the field the last value went into, and stops listening to it. */
  function forget() {
    last?.field.deref()?.removeEventListener("input", last.heard, true);
    last = null;
  }

  /** Keeps `element` as the field the value in the session `left` went into. */
  function remember(element, left) {
    forget();
    const kept = { field: new WeakRef(element), left, at: performance.now(), typed: false };
    kept.heard = (event) => {
      if (event.isTrusted) {
        kept.typed = true;
      }
    };
    element.addEventListener("input", kept.heard, true);
    last = kept;
  }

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
   * press leaves, and whether a value went into a field here - or the word of
   * why the module did not load. `kept` is the texts the background keeps,
   * `[settings, packs, session]`, `at` the page's address as the background
   * read it from the tab, with the browser's name and version as the background
   * read them, `today` the day in UTC from 1970.
   */
  async function press(kept, action, at, today) {
    let nkb;
    try {
      nkb = await loadModule();
    } catch (error) {
      module = null;
      return { refused: "module", detail: String(error?.message ?? error) };
    }
    const field = adapter.pageField(document, shadowRootOf);
    const left = nkb.press(kept, action, field, at, today);
    const into = field.put_into();
    if (into) {
      remember(into, left);
    }
    return { session: left, typed: into !== undefined };
  }

  /**
   * What the page says now of the field the last value on this page went
   * into: the session that press left, with the page's answer in it (the
   * module's page_answered), or nothing where no value went in here, the field
   * is gone from the page, or the tester has typed into it since.
   */
  async function pageAnswer() {
    const kept = last;
    const element = kept?.field.deref();
    if (!element?.isConnected || kept.typed) {
      return undefined;
    }
    try {
      const nkb = await loadModule();
      return nkb.page_answered(kept.left, since(kept.at), adapter.answerOf(element));
    } catch {
      return undefined;
    }
  }

  /**
   * The press of "Find a value" on this page: the text the window opens with,
   * offering the rule the field with the focus declares. Empty where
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

  // The check of a form that runs on this page: the module's, the form
  // adapter's, and when each field got its value, by its place.
  let checking = null;

  /** Ends the check that runs: the module's text of it, or nothing where the
   *  module failed under it. Either way the page may send its form again. */
  function endCheck() {
    const running = checking;
    checking = null;
    const stopped = running?.found.end();
    try {
      running?.filled.forEach((when, at) => running.check.read_again(at, since(when)));
      return running?.check.end(stopped);
    } catch {
      return undefined;
    } finally {
      release(running?.check);
    }
  }

  /** Gives the memory of a check back to the module. A module that failed in
   *  the middle of a call refuses that too, and keeps it. */
  function release(check) {
    try {
      check?.free();
    } catch {
      // The next load of the page starts the module anew.
    }
  }

  /** How many whole milliseconds passed since `when`, for the module. */
  function since(when) {
    return Math.min(Math.round(performance.now() - when), 0xffffffff);
  }

  /**
   * Starts a check of the form the focus is in: the module's text of it, with
   * every value planned and none typed, and how many fields it types into - or
   * the word of why the module did not load. `kept` is the copy of the
   * tester's folder and the text of the check before, and `mode`, `at` and
   * `today` go to the module as they are (`FormCheck`).
   */
  async function formStart(kept, mode, at, today) {
    // One the background gave up on, because the page did not answer in time.
    endCheck();
    let nkb;
    try {
      nkb = await loadModule();
    } catch (error) {
      module = null;
      return { refused: "module", detail: String(error?.message ?? error) };
    }
    const found = globalThis.nkbFormAdapter.formCheck(document, shadowRootOf);
    try {
      const where = [...at, found.scope, found.left];
      const check = new nkb.FormCheck(kept, mode, where, today, found.fields);
      checking = { check, found, filled: new Map() };
      return { form: check.text(), count: check.count() };
    } catch (error) {
      found.end();
      return { refused: "module", detail: String(error?.message ?? error) };
    }
  }

  /** Types the value of the field `at` of the check: the module's text after
   *  it. Nothing where no check runs here: the page was reloaded under it. */
  function formFill(at) {
    if (!checking) {
      return undefined;
    }
    const text = checking.check.fill(at);
    checking.filled.set(at, performance.now());
    return text;
  }

  /** Reads every field once more and ends the check: the module's text of
   *  it. */
  function formEnd() {
    return endCheck();
  }

  /** Puts back what the fields held before the check: how many hold it. */
  function formPutBack() {
    endCheck();
    return globalThis.nkbFormAdapter.putBack(document, shadowRootOf);
  }

  globalThis.nkbField = Object.freeze({
    press, findOpening, pageAnswer, formStart, formFill, formEnd, formPutBack,
  });
})();
