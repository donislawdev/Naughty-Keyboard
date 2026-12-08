// The side panel's controller: what the panel shows, handed to its view
// (panel-view.js), and what a click there does.
//
// What it shows is the module's model of what the extension keeps
// (`panel_model` in crates/nkb-web), with the browser's list of shortcuts
// beside it. It reads and never writes: a click that changes what the
// extension keeps goes to the background, the one place that writes it, and
// the panel draws again when the kept texts change. A Copy button copies here,
// in the click, which a clipboard asks for.

"use strict";

(() => {
  const ext = globalThis.browser ?? globalThis.chrome;
  const view = globalThis.nkbPanelView;
  const root = document.getElementById("panel");

  // The module's file, part of the extension.
  const MODULE_FILE = "nkb_web_bg.wasm";
  // A day of the calendar in milliseconds: the module counts days in UTC from
  // 1970-01-01, as the program does.
  const DAY_MS = 86400000;
  // How long a Copy button says it copied: the palette's two seconds.
  const COPIED_MS = 2000;
  // Where the background keeps the two texts (background.js).
  const SETTINGS = "settings";
  const SESSION = "session";

  // What the panel holds for as long as it is open: what the tester folded or
  // opened, and the Copy button that copied a moment ago.
  const open = { keys: true, last: true, report: false };
  let copied = null;
  let copiedTimer = 0;
  // The session the panel drew last, which its Copy buttons copy from.
  let drawn = "";
  // The drawing under way: a later one makes an earlier one stop short.
  let drawing = 0;
  // What the panel drew last - the two kept texts, the browser's commands and
  // the model - so a key in "Find a value" is answered and drawn at once,
  // without a round to the storage. Null while the module did not load.
  let last = null;
  // The browser's word for its system, which the report block's line ends
  // follow (`report_to_copy` in crates/nkb-web). Known from the first drawing,
  // before any Copy button stands.
  let system = "";
  // "Find a value" while it is open: where it stands, as the text the module
  // wrote for it. Null while it is closed. The window starts afresh at every
  // opening, as the program's does.
  let finding = null;
  // The length limit window while it is open, the same way: opened from the
  // row of the limit in "Find a value", which closes for it.
  let limiting = null;

  let module = null;
  let nkb = null;

  /** The module, compiled once while the panel is open. */
  function loadModule() {
    module ??= fetch(ext.runtime.getURL(MODULE_FILE))
      .then((response) => response.arrayBuffer())
      .then((bytes) => wasm_bindgen({ module_or_path: bytes }))
      .then(() => wasm_bindgen)
      .catch((error) => {
        module = null;
        throw error;
      });
    return module;
  }

  function text(key, ...substitutions) {
    return ext.i18n.getMessage(key, substitutions);
  }

  function today() {
    return Math.floor(Date.now() / DAY_MS);
  }

  function keys(commands) {
    return {
      fold: { label: text("panelShortcuts"), open: open.keys, does: "fold-keys",
        action: text("panelShortcutsAction") },
      rows: commands.filter((command) => command.description).map((command) => (
        command.shortcut
          ? { chord: command.shortcut, name: command.description }
          : { chord: text("panelNotSet"), name: command.description, unset: true })),
      change: { label: text("panelChangeShortcuts"), does: "change-shortcuts",
        action: text("panelChangeShortcutsAction") },
    };
  }

  /** The settings and the session as the background keeps them. */
  async function kept() {
    const [local, session] = await Promise.all([
      ext.storage.local.get(SETTINGS),
      ext.storage.session.get(SESSION),
    ]);
    return { settings: local[SETTINGS] ?? "", session: session[SESSION] ?? "" };
  }

  /** What the panel holds open, in the module's words for it. */
  function state() {
    return [
      ...(open.last ? ["last"] : []),
      ...(open.report ? ["report"] : []),
      ...(copied ? [copied] : []),
    ];
  }

  /** The panel when its module did not load: its name and why. */
  function broken(error, commands) {
    return {
      title: text("extName"), opens: null, counter: "", next: null, last: null, choices: [],
      keys: keys(commands),
      said: [{ text: text("panelModuleFailed", String(error?.message ?? error)), tone: "risk" }],
    };
  }

  /**
   * Draws the panel from what it drew last, with "Find a value" or the length
   * limit window over it while one is open - at once, for a key or a click in
   * the window.
   */
  function redraw() {
    if (!last) {
      return;
    }
    const find = finding === null ? null : JSON.parse(nkb.find_model(
      last.settings, last.session, finding, last.names, last.shortcuts, today()));
    const limit = limiting === null ? null : JSON.parse(nkb.limit_model(limiting));
    view.render(root, { ...last.model, find, limit }, on);
  }

  async function draw() {
    const mine = ++drawing;
    const [commands, platform] = await Promise.all([
      ext.commands.getAll(),
      ext.runtime.getPlatformInfo(),
    ]);
    system = platform.os;
    let read;
    try {
      nkb = await loadModule();
      const { settings, session } = await kept();
      const names = commands.map((command) => command.name);
      const shortcuts = commands.map((command) => command.shortcut ?? "");
      const model = JSON.parse(nkb.panel_model(settings, session, names, shortcuts, state(), today()));
      model.keys = keys(commands);
      read = { settings, session, names, shortcuts, model };
    } catch (error) {
      if (mine === drawing) {
        last = null;
        finding = null;
        limiting = null;
        view.render(root, broken(error, commands), on);
      }
      return;
    }
    if (mine === drawing) {
      drawn = read.session;
      last = read;
      redraw();
    }
  }

  /**
   * What a key or a click in "Find a value" came to, `text` as the module
   * gives it: where the window stands, or that it closed, and a choice for the
   * background to make. Answers whether the key was the window's.
   */
  function acted(text) {
    const done = JSON.parse(text);
    finding = done.close ? null : done.finding;
    if (done.choose) {
      ask({ choose: done.choose });
    }
    // The row of the length limit: its window opens in place of this one.
    if (typeof done.limiting === "string") {
      limiting = done.limiting;
    }
    redraw();
    return done.taken;
  }

  /**
   * What a key or a click in the length limit window came to, as the module
   * gives it: where the window stands, or that it closed, and its values for
   * the background to put in use. Answers whether the key was the window's.
   */
  function limitActed(text) {
    const done = JSON.parse(text);
    if (done.use) {
      ask({ limit: done.limiting });
    }
    limiting = done.close ? null : done.limiting;
    redraw();
    return done.taken;
  }

  /** What the panel's length limit window hears: true when a key was its own. */
  function inLimit(does, value) {
    if (limiting === null || !last) {
      return false;
    }
    switch (does) {
      case "limit-key":
        return limitActed(nkb.limit_key(limiting, String(value?.key ?? ""), value?.modifiers ?? []));
      case "limit-click":
        limitActed(nkb.limit_click(limiting, String(value?.part ?? ""), value?.at ?? 0));
        return true;
      default:
        return false;
    }
  }

  /** What the panel's "Find a value" hears: true when a key was its own. */
  function inFind(does, value) {
    if (finding === null || !last) {
      return false;
    }
    switch (does) {
      case "find-key":
        return acted(nkb.find_key(last.settings, last.session, finding,
          String(value?.key ?? ""), value?.modifiers ?? [], today()));
      case "find-click":
        acted(nkb.find_click(last.settings, last.session, finding, value, today()));
        return true;
      case "find-toggle":
        finding = nkb.find_toggle(last.settings, last.session, finding, value, today());
        redraw();
        return true;
      case "find-close":
        finding = null;
        redraw();
        return true;
      default:
        return false;
    }
  }

  // How long Copy of the report block waits for the background to ask the
  // page again what it says of the field. Past it the block is copied as drawn:
  // well inside the time a browser lets a click write the clipboard.
  const ANSWER_WAIT_MS = 1000;

  /**
   * Copies the report block with what the page says of the field now: the
   * background asks the page again first, and a page that checks a field when
   * the focus leaves it has answered once the tester clicked here.
   */
  async function copyReport(does) {
    const answer = await Promise.race([
      ext.runtime.sendMessage({ answer: true }).catch(() => undefined),
      new Promise((resolve) => {
        setTimeout(resolve, ANSWER_WAIT_MS);
      }),
    ]);
    const session = typeof answer?.session === "string" ? answer.session : drawn;
    copy(does, "report", nkb?.report_to_copy(session, system));
  }

  /** Hands what the panel asks for to the background, which writes it. */
  function ask(message) {
    ext.runtime.sendMessage(message).catch(() => {});
  }

  /**
   * Copies `copiedText` in the click that asked for it: the button `does`
   * names says so for a moment, and a copy the browser refused is said by the
   * background, `kind` being what it was - a value or the report block.
   */
  function copy(does, kind, copiedText) {
    if (copiedText === undefined) {
      return;
    }
    navigator.clipboard.writeText(copiedText).then(() => {
      copied = does;
      clearTimeout(copiedTimer);
      copiedTimer = setTimeout(() => {
        copied = null;
        draw();
      }, COPIED_MS);
      draw();
    }, (error) => ask({ failed: kind, detail: String(error?.message ?? error) }));
  }

  /**
   * The browser's own page of shortcuts. Firefox opens it on request, Chrome
   * as a tab: an extension may open that one page of Chrome's.
   */
  function openShortcutSettings() {
    if (ext.commands.openShortcutSettings) {
      ext.commands.openShortcutSettings();
    } else {
      ext.tabs.create({ url: "chrome://extensions/shortcuts" });
    }
  }

  function on(does, value) {
    if (String(does).startsWith("find-")) {
      return inFind(does, value);
    }
    if (String(does).startsWith("limit-")) {
      return inLimit(does, value);
    }
    switch (does) {
      case "open-packs":
        // The pack's name opens "Find a value", on the pack in use.
        finding = "";
        redraw();
        break;
      case "fold-keys":
        open.keys = !open.keys;
        draw();
        break;
      case "fold-last":
        open.last = !open.last;
        draw();
        break;
      case "fold-report":
        open.report = !open.report;
        draw();
        break;
      case "change-shortcuts":
        openShortcutSettings();
        break;
      case "copy-next":
        copy(does, "copy", nkb?.value_text(drawn, value, today()));
        break;
      case "copy-last":
        copy(does, "copy", nkb?.last_value_text(drawn));
        break;
      case "copy-report":
        copyReport(does);
        break;
      case "way":
        ask({ way: value });
        break;
      case "back-one-value":
      case "skip-value":
        // The arrows walk the pack as their shortcuts do.
        ask({ press: does });
        break;
      default:
        break;
    }
  }

  // The name of the port to the background (background.js).
  const PANEL_PORT = "panel";

  /**
   * Tells Chrome's background that this panel is open, and in which window,
   * so the shortcut that opened it closes it: the background asks, the panel
   * closes itself. A background that ends takes the port with it, and the
   * panel tells the next one. Firefox toggles its sidebar itself.
   */
  async function holdPort() {
    const { id } = await ext.windows.getCurrent();
    const port = ext.runtime.connect({ name: PANEL_PORT });
    port.onMessage.addListener((message) => {
      if (message?.close === true) {
        window.close();
      }
    });
    port.onDisconnect.addListener(() => {
      holdPort().catch(() => {});
    });
    port.postMessage({ window: id });
  }

  if (ext.sidePanel) {
    holdPort().catch(() => {});
  }

  // Where the background asks the panel to open "Find a value", and the text
  // the window opens with (background.js).
  const FIND = "find";
  const OPENING = "find-opening";

  /**
   * The shortcut of "Find a value" was pressed in a page: the window opens,
   * or stays where it stands when it is open, and the background hears that
   * the request was taken. `request` is the time of the press, or nothing, and
   * `opening` the text the window opens with: the length limit of the field
   * the shortcut was pressed in, which an open window takes too. The length
   * limit window gives way to it.
   */
  function requested(request, opening) {
    if (!Number.isFinite(request)) {
      return;
    }
    const fresh = typeof opening === "string" ? opening : "";
    finding = finding === null || !nkb ? fresh : nkb.find_reopened(finding, fresh);
    limiting = null;
    ask({ found: request });
    redraw();
  }

  // What the background wrote, a shortcut set on the browser's page while the
  // panel is open (Firefox says so, Chrome does not, and the panel reads the
  // shortcuts again when it comes back into view).
  ext.storage.onChanged.addListener((changes, area) => {
    if (area === "session" && changes[FIND]) {
      requested(changes[FIND].newValue, changes[OPENING]?.newValue);
    }
    if ((area === "local" && changes[SETTINGS]) || (area === "session" && changes[SESSION])) {
      draw();
    }
  });
  // A panel the shortcut opened finds the request waiting.
  ext.storage.session.get([FIND, OPENING])
    .then((kept) => requested(kept[FIND], kept[OPENING]), () => {});
  ext.commands.onChanged?.addListener(draw);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) {
      draw();
    }
  });
  draw();
})();
