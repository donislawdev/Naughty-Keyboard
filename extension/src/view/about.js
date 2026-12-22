// About, drawn in place of the panel.
//
// The program's About window drawn over the panel as "Find a value" is,
// opened from the About link at the panel's foot: what the extension is,
// its facts in a column of labels and a column of values, and the
// licence's notices in the quiet role - the module writes every word and
// every fact (`about.rs` in crates/nkb-web), the layout is the program's
// (`about.slint`). Esc, the cross and Close close it.

import { button, element } from "./parts.js";
import { closeOnEscape, dialog, hintBar, windowHead } from "./window.js";

/**
 * A fact's value with a place to break after each dot and slash, so an
 * address too long for a narrow panel breaks between its parts, not inside
 * a word. The places are elements, not characters: a copy of the text
 * holds the text.
 */
function factValue(text) {
  const made = element("dd", "body wrap");
  for (const [at, part] of text.split(/(?<=[./])/).entries()) {
    if (at) {
      made.append(element("wbr"));
    }
    made.append(part);
  }
  return made;
}

function aboutWindow(about, on) {
  const made = dialog(about.heading);
  const head = windowHead(about.heading, about.closeAction, "about-close",
    () => on("about-close"));

  const said = element("section", "band");
  said.append(element("div", "body wrap", about.summary));
  const facts = element("dl", "facts");
  for (const fact of about.facts) {
    facts.append(element("dt", "small muted", fact.label), factValue(fact.value));
  }
  const listed = element("section", "band");
  listed.append(facts);
  const notices = element("section", "band");
  for (const notice of [about.copyright, about.warranty, about.licence]) {
    notices.append(element("div", "small muted wrap", notice));
  }
  const body = element("div", "about-body");
  body.append(said, listed, notices);

  const foot = hintBar([], button({ label: about.close, does: "about-close",
    action: about.closeAction, primary: true }, on));
  closeOnEscape(made, () => on("about-close"));
  made.append(head, body, foot);
  return made;
}

/** Draws the About window in place of the panel, the keyboard on Close. */
export function renderAbout(root, about, on) {
  root.replaceChildren(aboutWindow(about, on));
  root.querySelector("button.primary").focus({ preventScroll: true });
}
