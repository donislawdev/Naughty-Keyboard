// The side panel's controller: what the panel shows, handed to its view
// (panel-view.js), and what a click there does.
//
// Until the sequence runs in the extension it shows the extension's name and
// every action with the shortcut the browser gives it now, and opens the
// browser's page of shortcuts for the ones it gives none.

"use strict";

(() => {
  const ext = globalThis.browser ?? globalThis.chrome;
  const view = globalThis.nkbPanelView;
  const root = document.getElementById("panel");

  // What the tester folded or opened, for as long as the panel is open.
  const open = { keys: true };

  function text(key) {
    return ext.i18n.getMessage(key);
  }

  async function keys() {
    const commands = await ext.commands.getAll();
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

  async function draw() {
    view.render(root, {
      title: text("extName"),
      opens: null,
      counter: "",
      next: null,
      last: null,
      choices: [],
      keys: await keys(),
      said: [],
    }, on);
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

  function on(does) {
    if (does === "fold-keys") {
      open.keys = !open.keys;
      draw();
    } else if (does === "change-shortcuts") {
      openShortcutSettings();
    }
  }

  // A shortcut set on the browser's page while the panel is open: Firefox says
  // so, Chrome does not, and the panel reads the shortcuts again when it comes
  // back into view.
  ext.commands.onChanged?.addListener(draw);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) {
      draw();
    }
  });
  draw();
})();
