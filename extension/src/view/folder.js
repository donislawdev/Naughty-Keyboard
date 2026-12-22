// "Pack folder", drawn in place of the panel.
//
// The window of the tester's own packs, opened from the head of "Find a
// value": where the imported copy comes from, what `nkb lint` says of each
// of its packs that has something to say, and the two actions - import a
// folder, the main one, and forget the packs. The module writes every word
// (`folder.rs` in crates/nkb-web). The lines of `nkb lint` are monospaced
// and wrap: in a panel a third of the width of a terminal, a line kept
// whole showed its file and its code and hid what it says.

import { button, element, facts } from "./parts.js";
import { closeOnEscape, dialog, drawWindow, hintBar, windowHead } from "./window.js";

/** One pack with something to say: its line, and `nkb lint`'s under it. */
function folderPack(spec) {
  const made = element("div", "band");
  made.append(element("div", spec.fault ? "said risk" : "said", spec.title));
  if (spec.lines.length) {
    made.append(element("div", "report wrapped", spec.lines.join("\n")));
  }
  return made;
}

function folderWindow(folder, on) {
  const made = dialog(folder.heading);
  const head = windowHead(folder.heading, folder.closeAction, "folder-close",
    () => on("folder-close"));

  const about = element("section", "band");
  about.append(element("div", "body", folder.summary), facts("small", folder.from));
  if (folder.state) {
    about.append(facts("small muted", folder.state));
  }
  if (folder.misnamed) {
    about.append(element("div", "said risk", folder.misnamed));
  }
  if (folder.news) {
    about.append(element("div", folder.news.fault ? "said risk" : "said ok", folder.news.said));
  }

  const packs = element("div", "find-list folder-list");
  if (folder.packs.length) {
    const heading = element("div", "band small", folder.problems);
    packs.append(heading, ...folder.packs.map(folderPack));
  }

  const actions = [];
  if (folder.forget) {
    actions.push(button({ label: folder.forget, does: "folder-forget",
      action: folder.forgetAction }, on));
  }
  actions.push(button({ label: folder.import, does: "folder-import",
    action: folder.importAction, primary: true }, on));
  const foot = hintBar([], ...actions);
  foot.querySelector(".hint-keys").append(element("span", "", folder.asks));

  closeOnEscape(made, () => on("folder-close"));
  made.append(head, about, packs, foot);
  return made;
}

/**
 * Draws the pack folder window in place of the panel. The keyboard is the main
 * action's, unless another button had it.
 */
export function renderFolder(root, folder, on, kept) {
  drawWindow(root, folderWindow(folder, on), kept, { list: ".folder-list", first: "button.primary" });
}
