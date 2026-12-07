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

"use strict";

/**
 * @typedef {{text: string, mark?: boolean}} Piece
 *   A run of a value as the preview shows it: `mark` is a stand-in for a
 *   character a reader cannot see.
 * @typedef {{text: string, tone?: "risk" | "ok"}} Pill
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
 * @typedef {{pill: Pill, sentence: string, notes: string[]}} Kept
 * @typedef {{name: string, target: string, preview: Piece[], facts: string[],
 *   lines: string[], pills: Pill[], kept: Kept | null}} SentValue
 * @typedef {{label: string, open: boolean, does: string, action: string}} Fold
 * @typedef {{fold: Fold, copy: Button, text: string}} Report
 * @typedef {{fold: Fold, empty: string, copy: Button | null, value: SentValue | null,
 *   report: Report | null}} Last
 * @typedef {{label: string, options: Button[], chosen: number}} Choice
 * @typedef {{chord: string, name: string, unset?: boolean}} KeyRow
 * @typedef {{fold: Fold, rows: KeyRow[], change: Button}} Keys
 * @typedef {{text: string, tone?: "risk" | "ok", button?: Button}} Said
 * @typedef {{title: string, opens: Button | null, counter: string, next: Next | null,
 *   last: Last | null, choices: Choice[], keys: Keys | null, said: Said[]}} Model
 */

(() => {
  /** An element with a class and, when given, a text. */
  function element(tag, className, text) {
    const made = document.createElement(tag);
    if (className) {
      made.className = className;
    }
    if (text !== undefined) {
      made.textContent = text;
    }
    return made;
  }

  /**
   * A line that is cut at the end where it is too long, with the whole of it in
   * a tooltip - every cut text says what it cut (the owner's point 5,
   * 2026-11-16).
   */
  function line(className, text) {
    const made = element("div", "cut " + className, text);
    made.title = text;
    return made;
  }

  function button(spec, on) {
    const kinds = ["button", spec.primary ? "primary" : "", spec.arrow ?? ""];
    const made = element("button", kinds.filter(Boolean).join(" "), spec.done || spec.label);
    made.type = "button";
    made.dataset.does = spec.does;
    made.dataset.value = spec.value ?? "";
    if (spec.action) {
      made.title = spec.action;
    }
    if (spec.enabled === false) {
      made.disabled = true;
    }
    made.addEventListener("click", () => on(spec.does, spec.value));
    return made;
  }

  function pill(spec) {
    return element("span", spec.tone ? "pill " + spec.tone : "pill", spec.text);
  }

  function pills(list) {
    const row = element("div", "pills");
    row.append(...list.map(pill));
    return row;
  }

  /**
   * The value itself, monospaced on its own ground, stand-ins marked. Left to
   * right whatever it starts with, as the program shows it, so that a cut
   * always takes its end and never its start.
   */
  function sample(pieces) {
    const made = element("div", "sample");
    made.dir = "ltr";
    for (const piece of pieces) {
      made.append(element("span", piece.mark ? "mark" : "", piece.text));
    }
    made.title = pieces.map((piece) => piece.text).join("");
    return made;
  }

  /** A heading that folds what stands under it, and what else is on its row. */
  function fold(spec, on, ...beside) {
    const row = element("div", "row");
    const opener = element("button", "fold", spec.label);
    opener.type = "button";
    opener.dataset.does = spec.does;
    opener.dataset.value = "";
    opener.title = spec.action;
    opener.setAttribute("aria-expanded", spec.open ? "true" : "false");
    opener.addEventListener("click", () => on(spec.does));
    row.append(opener, element("div", "grow"), ...beside);
    return row;
  }

  function header(model, on) {
    const band = element("header", "chrome row");
    if (model.opens) {
      // The name, cut where it is long, and the mark of a list to choose from
      // after it, which the cut never takes.
      const opener = element("button", "opener grow");
      opener.append(line("title", model.title), element("span", "chevron"));
      opener.type = "button";
      opener.dataset.does = model.opens.does;
      opener.dataset.value = "";
      opener.title = model.opens.action;
      opener.addEventListener("click", () => on(model.opens.does));
      band.append(opener);
    } else {
      band.append(line("title grow", model.title));
    }
    if (model.counter) {
      band.append(element("span", "counter", model.counter));
    }
    return band;
  }

  /** A line of facts that wraps rather than cut: a page's address, the counts. */
  function facts(className, text) {
    return element("div", "wrap " + className, text);
  }

  function nextBand(next, on) {
    const band = element("section", "band");
    const top = element("div", "row");
    top.append(element("div", "small grow", next.heading), button(next.back, on), button(next.skip, on));
    band.append(top);
    const value = next.value;
    if (value) {
      // The name keeps the row with its button, and the pills stand under it:
      // in a narrow panel a pill beside the name would leave it a few letters.
      const named = element("div", "row");
      named.append(line("name grow", value.name), button(value.copy, on));
      band.append(named);
      if (value.pills.length) {
        band.append(pills(value.pills));
      }
      band.append(sample(value.preview));
      for (const fact of value.facts) {
        band.append(facts("small", fact));
      }
      if (value.breaks) {
        const breaks = element("div", "small breaks", value.breaks);
        breaks.title = value.breaks;
        band.append(breaks);
      }
    }
    for (const said of next.lines) {
      band.append(element("div", "small", said));
    }
    return band;
  }

  function lastBand(last, on) {
    const band = element("section", "band");
    band.append(fold(last.fold, on, ...(last.copy && last.value ? [button(last.copy, on)] : [])));
    const value = last.value;
    if (!value) {
      band.append(element("div", "small muted", last.empty));
      return band;
    }
    band.append(line("name", value.name));
    if (!last.fold.open) {
      return band;
    }
    band.append(facts("small", value.target), sample(value.preview));
    for (const fact of value.facts) {
      band.append(facts("small", fact));
    }
    for (const said of value.lines) {
      band.append(facts("small mono", said));
    }
    band.append(pills(value.pills));
    if (value.kept) {
      const kept = element("div", "kept");
      const verdict = element("div", "row");
      verdict.append(pill(value.kept.pill), element("div", "grow body", value.kept.sentence));
      kept.append(verdict);
      for (const note of value.kept.notes) {
        kept.append(element("div", "small", note));
      }
      band.append(kept);
    }
    if (last.report) {
      band.append(fold(last.report.fold, on, button(last.report.copy, on)));
      if (last.report.fold.open) {
        band.append(element("pre", "report", last.report.text));
      }
    }
    return band;
  }

  function choicesBand(choices, on) {
    const band = element("section", "band");
    for (const choice of choices) {
      const row = element("div", "row");
      const group = element("div", "switch");
      group.setAttribute("role", "radiogroup");
      group.setAttribute("aria-label", choice.label);
      choice.options.forEach((option, at) => {
        const made = button({ ...option, primary: at === choice.chosen }, on);
        made.setAttribute("role", "radio");
        made.setAttribute("aria-checked", at === choice.chosen ? "true" : "false");
        group.append(made);
      });
      row.append(element("div", "small label", choice.label), group);
      band.append(row);
    }
    return band;
  }

  function keysBand(keys, on) {
    const band = element("section", "band");
    band.append(fold(keys.fold, on));
    if (keys.fold.open) {
      const grid = element("dl", "keys");
      for (const row of keys.rows) {
        grid.append(element("dt", row.unset ? "unset" : "", row.chord), element("dd", "", row.name));
      }
      const change = element("div", "row");
      change.append(button(keys.change, on));
      band.append(grid, change);
    }
    return band;
  }

  function statusBand(said, on) {
    const band = element("section", "status");
    for (const one of said) {
      const row = element("div", "row");
      row.append(element("p", one.tone ? "said grow " + one.tone : "said grow", one.text));
      if (one.button) {
        row.append(button(one.button, on));
      }
      band.append(row);
    }
    return band;
  }

  /**
   * Draws `model` into `root` in place of what it held. `on(does, value)` hears
   * every click.
   *
   * @param {HTMLElement} root
   * @param {Model} model
   * @param {(does: string, value?: string) => void} on
   */
  function render(root, model, on) {
    const focused = root.ownerDocument.activeElement;
    const kept = focused && root.contains(focused) ? [focused.dataset.does, focused.dataset.value] : null;
    // What the next press sends stays in view with the pack above it, and what
    // the tool says stays at the bottom, while the rest scrolls between - the
    // palette's rule on a screen too short for it.
    const top = element("div", "top");
    top.append(header(model, on));
    if (model.next) {
      top.append(nextBand(model.next, on));
    }
    const bands = [top];
    if (model.last) {
      bands.push(lastBand(model.last, on));
    }
    if (model.choices.length) {
      bands.push(choicesBand(model.choices, on));
    }
    if (model.keys) {
      bands.push(keysBand(model.keys, on));
    }
    if (model.said.length) {
      bands.push(statusBand(model.said, on));
    }
    root.replaceChildren(...bands);
    if (kept) {
      const again = [...root.querySelectorAll("button")].find(
        (made) => made.dataset.does === kept[0] && made.dataset.value === kept[1]);
      again?.focus();
    }
  }

  globalThis.nkbPanelView = Object.freeze({ render });
})();
