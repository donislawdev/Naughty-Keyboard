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

  async function draw() {
    const mine = ++drawing;
    const commands = await ext.commands.getAll();
    let model;
    try {
      nkb = await loadModule();
      const { settings, session } = await kept();
      drawn = session;
      model = JSON.parse(nkb.panel_model(settings, session,
        commands.map((command) => command.name),
        commands.map((command) => command.shortcut ?? ""),
        state(), today()));
      model.keys = keys(commands);
    } catch (error) {
      model = broken(error, commands);
    }
    if (mine === drawing) {
      view.render(root, model, on);
    }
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
    switch (does) {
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
        copy(does, "copy", nkb?.value_text(value, today()));
        break;
      case "copy-last":
        copy(does, "copy", nkb?.last_value_text(drawn));
        break;
      case "copy-report":
        copy(does, "report", nkb?.report_to_copy(drawn));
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

  // What the background wrote, a shortcut set on the browser's page while the
  // panel is open (Firefox says so, Chrome does not, and the panel reads the
  // shortcuts again when it comes back into view).
  ext.storage.onChanged.addListener((changes, area) => {
    if ((area === "local" && changes[SETTINGS]) || (area === "session" && changes[SESSION])) {
      draw();
    }
  });
  ext.commands.onChanged?.addListener(draw);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) {
      draw();
    }
  });
  draw();
})();
