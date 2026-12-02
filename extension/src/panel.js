// The side panel, until stage 3 of the extension puts the palette here: the
// extension's name and every action with the shortcut the browser gives it now.

"use strict";

const ext = globalThis.browser ?? globalThis.chrome;

function text(key) {
  return ext.i18n.getMessage(key);
}

async function showShortcuts() {
  const list = document.getElementById("shortcuts");
  const commands = await ext.commands.getAll();
  for (const command of commands) {
    if (!command.description) {
      continue;
    }
    const row = document.createElement("li");
    const name = document.createElement("span");
    name.textContent = command.description;
    const shortcut = document.createElement("span");
    shortcut.className = "shortcut";
    shortcut.textContent = command.shortcut || text("panelNotSet");
    row.append(name, shortcut);
    list.append(row);
  }
}

document.getElementById("title").textContent = text("extName");
document.getElementById("shortcuts-heading").textContent = text("panelShortcuts");
showShortcuts();
