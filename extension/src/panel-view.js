// The side panel's view: it draws a model and holds no logic.
//
// Everything it shows arrives as finished text in the model, and everything the
// tester does leaves as one call, `on(does, value)` - the program's palette is
// built the same way (untouchable rules 9 and 11, the owner's GUI rule 15).
// What the model holds and when it changes is the controller's business.
//
// The panel is drawn again whole at every change of the model. It is small,
// and a whole drawing cannot leave a band of the last model behind. The button
// that had the keyboard keeps it: it is found again by what it does.
//
// Text from a pack - a value's name, what it breaks, the value itself - is
// somebody else's text, from a team's folder as much as from the catalogue. It
// only ever becomes the text of an element, never markup.
//
// The bands of the panel stand in view/bands.js, and each window drawn in place
// of the panel in a file of its own: view/find.js, view/generator.js,
// view/folder.js, view/form.js, view/tools.js and view/about.js. What they are made of is in
// view/parts.js and view/window.js.

import { renderAbout } from "./view/about.js";
import {
  choicesBand, formBand, header, keysBand, lastBand, linksBand, nextBand, statusBand,
} from "./view/bands.js";
import { renderFind } from "./view/find.js";
import { renderFolder } from "./view/folder.js";
import { renderForm } from "./view/form.js";
import { renderGenerator } from "./view/generator.js";
import { element, foundAgain } from "./view/parts.js";
import { renderTools } from "./view/tools.js";
import { announce } from "./view/window.js";

/**
 * @typedef {{text: string, mark?: boolean}} Piece
 *   A run of a value as the preview shows it: `mark` is a stand-in for a
 *   character a reader cannot see.
 * @typedef {{text: string, tone?: "risk" | "ok" | "accent"}} Pill
 * @typedef {{label: string, does: string, value?: string, action?: string,
 *   enabled?: boolean, done?: string, primary?: boolean, arrow?: "back" | "skip"}} Button
 *   `does` is what a click hands on, `action` what the click does in words for
 *   the tooltip and the screen reader, `done` the word it says for a moment
 *   after it worked, `arrow` the way a button that walks the pack points.
 * @typedef {{name: string, pills: Pill[], copy: Button, preview: Piece[],
 *   facts: string[], breaks: string}} NextValue
 * @typedef {{heading: string, back: Button, skip: Button, value: NextValue | null,
 *   lines: string[]}} Next
 *   `lines` say what stepping back and repeating type, at the end of a pack too.
 * @typedef {{pill: Pill, sentence: string, notes: string[], page: string}} Kept
 * @typedef {{name: string, target: string, preview: Piece[], facts: string[],
 *   lines: string[], pills: Pill[], kept: Kept | null}} SentValue
 * @typedef {{label: string, open: boolean, does: string, action: string}} Fold
 * @typedef {{fold: Fold, copy: Button, text: string}} Report
 * @typedef {{fold: Fold, empty: string, asks: boolean, copy: Button | null,
 *   value: SentValue | null, report: Report | null}} Last
 *   `asks` is set where `empty` asks for the shortcut that types a value,
 *   which the browser can start unset, and the way to set it stands under it.
 * @typedef {{label: string, options: Button[], chosen: number}} Choice
 * @typedef {{chord: string, name: string, unset?: boolean, taken?: boolean}} KeyRow
 *   `taken` is a shortcut that opens a menu of the browser instead.
 * @typedef {{fold: Fold, rows: KeyRow[], change: Button, warning?: string}} Keys
 *   `warning` says which shortcuts are taken, and stands with the list folded
 *   too.
 * @typedef {{text: string, tone?: "risk" | "ok", button?: Button}} Said
 * @typedef {{text: string, risky: boolean, current: boolean}} Badge
 * @typedef {{kind: "heading" | "fold" | "pack" | "value" | "restart" | "generator" | "own-packs",
 *   title: string,
 *   detail: string, aside?: string, badge: Badge | null, current: boolean,
 *   enabled: boolean, key?: string, fold: boolean | null, tree: boolean, child: boolean,
 *   selected: boolean}} FindRow
 *   `fold` is whether what the row folds is open, null for a row that folds
 *   nothing, `tree` a row that keeps the column of fold marks, `child` a row
 *   that stands under another.
 * @typedef {{key: string, does: string}} Hint
 * @typedef {{heading: string, close: string, folder: Button, current: string,
 *   query: string, prompt: string, wake: string, summary: string, empty: string,
 *   rows: FindRow[], hints: Hint[]}} Find
 *   `wake` is what the empty query line says while the keyboard is elsewhere,
 *   and `folder` the button in the window's head that opens the pack folder
 *   window.
 * @typedef {{label: string, text: string, fault: boolean, keyboard: boolean}} RuleLine
 *   A line to type into: `fault` is one that stands in the way of a list,
 *   `keyboard` the one the digits go to.
 * @typedef {{label: string, options: {label: string, on: boolean}[]}} RuleChoice
 * @typedef {{name: string, detail: string, refused: boolean, side: string,
 *   selected: boolean}} MadeRow
 *   `side` is the pill that says what a field that keeps to the rule does with
 *   the value, and `detail` how long it is or the value itself.
 * @typedef {{heading: string, close: string, lines: RuleLine[],
 *   choices: RuleChoice[], values: MadeRow[], account: string, empty: string,
 *   use: string, useAction: string, usable: boolean, hints: Hint[]}} Generator
 * @typedef {{title: string, fault: boolean, lines: string[]}} FolderPack
 *   A pack of the imported folder with something to say: the lines are
 *   `nkb lint`'s.
 * @typedef {{heading: string, summary: string, close: string, closeAction: string,
 *   import: string, importAction: string, forget?: string, forgetAction: string,
 *   asks: string, from: string, state?: string, misnamed?: string,
 *   problems: string, packs: FolderPack[], news?: Said | null}} Folder
 *   `forget` is there only while a folder is imported, and `news` is what
 *   came of the last click: the controller's, not the module's model.
 * @typedef {{label: string, does: string, value: string, heart?: boolean}} Link
 *   A link at the panel's foot: `heart` draws the palette's heart before the
 *   words.
 * @typedef {{label: string, value: string}} Fact
 * @typedef {{heading: string, summary: string, facts: Fact[], copyright: string,
 *   warranty: string, licence: string, close: string, closeAction: string}} About
 * @typedef {{part: "text" | "first" | "second", label: string, pieces: Piece[],
 *   note?: string, warning?: string, placeholder: string, clear: string,
 *   empty: boolean, keyboard: boolean}} ToolBox
 *   `note` says how much of a long text the box shows, `warning` what the
 *   browser changed in a paste, `keyboard` the box the keys go to.
 * @typedef {{heading?: boolean, shown: string, mark: boolean, codePoint?: string,
 *   name: string, broken: boolean, detail: string}} CharacterRow
 *   A character of a text, or the heading of a change, which is a name alone.
 *   `broken` is half of a character: a surrogate without its partner.
 * @typedef {{heading: string, close: string,
 *   tools: {label: string, detail: string, on: boolean}[], boxes: ToolBox[],
 *   facts: Fact[], verdict: {pill?: Pill, sentence: string} | null, count: number,
 *   empty: string, note: string, hints: Hint[],
 *   rowsFrom: (first: number, many: number) => CharacterRow[]}} Tools
 *   `count` is how many rows the list has, and `rowsFrom` gives the ones the
 *   view draws. `note` says why a paste or a key put nothing in a box.
 * @typedef {{text: string, open: Button}} FormOffer
 * @typedef {{field: string, pill: Pill | null, marks: Pill[], value: string,
 *   preview: Piece[], facts: string[], sentence: string, notes: string[],
 *   page: string}} FormRow
 *   A field of the form: `value` names the value it got, `pill` says what it
 *   kept, and `marks` what the browser's checks and the page say against that.
 * @typedef {{heading: string, close: string, lead: string[], page: string,
 *   counts: Pill[], said: Said[], live: string, fields: string, copy: Button | null,
 *   rows: FormRow[], buttons: Button[], asksPress: boolean}} Form
 *   `lead` says what the check does, before the first one, `live` how far it is,
 *   the main action is the first of `buttons`, and `asksPress` whether the
 *   window asked for the shortcut the panel starts the check on.
 * @typedef {{title: string, opens: Button | null, counter: string, counted: string,
 *   next: Next | null, form?: FormOffer | null,
 *   last: Last | null, choices: Choice[], keys: Keys | null, said: Said[],
 *   links?: Link[], find?: Find | null, generator?: Generator | null,
 *   folder?: Folder | null, about?: About | null, tools?: Tools | null,
 *   check?: Form | null}} Model
 *   `links` stand at the panel's foot. `find` is "Find a value", `generator`
 *   the generator window and `folder` the pack folder window opened from
 *   it, `about` and `tools` the windows opened from their links, and `check`
 *   the window opened from `form`, each drawn in place of the panel while it is
 *   open.
 */

/** The bands of the panel, from top to bottom. */
function bands(model, on) {
  // What the next press sends stays in view with the pack above it, and what
  // the tool says stays at the bottom, while the rest scrolls between - the
  // palette's rule on a screen too short for it.
  const top = element("div", "top");
  top.append(header(model, on));
  if (model.next) {
    top.append(nextBand(model.next, on));
  }
  const made = [top];
  if (model.form) {
    made.push(formBand(model.form, on));
  }
  if (model.last) {
    made.push(lastBand(model.last, model.keys, on));
  }
  if (model.choices.length) {
    made.push(choicesBand(model.choices, on));
  }
  if (model.keys) {
    made.push(keysBand(model.keys, on));
  }
  if (model.links?.length) {
    made.push(linksBand(model.links, on));
  }
  if (model.said.length) {
    made.push(statusBand(model.said, on));
  }
  return made;
}

/**
 * Where the keyboard goes in the panel just drawn: `kept`, what had it, unless
 * that was in a window that closed. Then it goes back to what opened the window,
 * the pack's name or a link at the panel's foot.
 */
function backFrom(kept, model) {
  if (kept && /^(find|generator|folder)-/.test(String(kept[0]))) {
    return [model.opens?.does, ""];
  }
  if (kept && String(kept[0]).startsWith("form-") && kept[0] !== "form-open") {
    return ["form-open", ""];
  }
  if (kept && kept[0] === "about-close") {
    return ["about-open", ""];
  }
  if (kept && String(kept[0]).startsWith("tools-") && kept[0] !== "tools-open") {
    return ["tools-open", ""];
  }
  return kept;
}

/**
 * Draws `model` into `root` in place of what it held. `on(does, value)` hears
 * every click, and every key pressed in "Find a value", in the generator
 * window and in the Tools window - for which it answers whether the key was the
 * window's.
 *
 * @param {HTMLElement} root
 * @param {Model} model
 * @param {(does: string, value?: any) => boolean | void} on
 */
function render(root, model, on) {
  const focused = root.ownerDocument.activeElement;
  const kept = focused && root.contains(focused) ? [focused.dataset.does, focused.dataset.value] : null;
  announce(root, model.check?.live ?? "");
  if (model.about) {
    renderAbout(root, model.about, on);
  } else if (model.tools) {
    renderTools(root, model.tools, on, kept);
  } else if (model.check) {
    renderForm(root, model.check, on, kept);
  } else if (model.folder) {
    renderFolder(root, model.folder, on, kept);
  } else if (model.generator) {
    renderGenerator(root, model.generator, on, kept);
  } else if (model.find) {
    renderFind(root, model.find, on, kept);
  } else {
    root.replaceChildren(...bands(model, on));
    foundAgain(root, backFrom(kept, model))?.focus();
  }
}

// The controller (panel.js) and the gallery are plain scripts, loaded after this
// one, and take the view from here.
globalThis.nkbPanelView = Object.freeze({ render });
