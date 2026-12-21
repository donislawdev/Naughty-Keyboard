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
 * @typedef {{kind: "heading" | "fold" | "pack" | "value" | "restart" | "limit", title: string,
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
 *   and `folder` the link to the pack folder window in the window's head.
 * @typedef {{part: "most" | "least", label: string, digits: string, fault: boolean,
 *   keyboard: boolean}} LimitNumber
 *   `fault` is a number that stands in the way of a list, `keyboard` the one
 *   the digits go to.
 * @typedef {{label: string, on: boolean}} LimitUnit
 * @typedef {{name: string, length: string, outside: boolean, side: string,
 *   selected: boolean}} LimitLine
 *   `side` is the pill that says on which side of the limit the value is.
 * @typedef {{heading: string, close: string, numbers: LimitNumber[],
 *   unit: string, units: LimitUnit[], lines: LimitLine[], account: string,
 *   empty: string, use: string, usable: boolean, hints: Hint[]}} Limit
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
 * @typedef {{title: string, opens: Button | null, counter: string, counted: string,
 *   next: Next | null,
 *   last: Last | null, choices: Choice[], keys: Keys | null, said: Said[],
 *   links?: Link[], find?: Find | null, limit?: Limit | null,
 *   folder?: Folder | null, about?: About | null}} Model
 *   `links` stand at the panel's foot. `find` is "Find a value", and `limit`
 *   the length limit window and `folder` the pack folder window opened from
 *   it, and `about` the About window opened from its link, each drawn in place
 *   of the panel while it is open.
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
    // An arrow's word is only the number of the value it steps to, so its
    // name is what a click does (`UX-GUI-103`).
    if (spec.arrow && spec.action) {
      made.setAttribute("aria-label", spec.action);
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
      // The counter, and the word that says what it counts: beside "value 5
      // of 12" a bare "4 / 12" read as a third place in the pack.
      band.append(element("span", "counter", model.counter));
      if (model.counted) {
        band.append(element("span", "small counted", model.counted));
      }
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

  function lastBand(last, keys, on) {
    const band = element("section", "band");
    band.append(fold(last.fold, on, ...(last.copy && last.value ? [button(last.copy, on)] : [])));
    const value = last.value;
    if (!value) {
      // Where the sentence asks for a shortcut, it is the next step and not
      // context, so it is not dimmed, and the way to the browser's page of
      // shortcuts stands right under it - the same button as the one at the
      // foot of the panel (`UX-GUI-107`).
      band.append(element("div", last.asks ? "small" : "small muted", last.empty));
      if (last.asks && keys) {
        const ask = element("div", "row");
        ask.append(button(keys.change, on));
        band.append(ask);
      }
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
      // What the page says of the field, and when that was read.
      if (value.kept.page) {
        kept.append(element("div", "small", value.kept.page));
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
    const change = element("div", "row");
    change.append(button(keys.change, on));
    // The way to set another shortcut stands right under the sentence that asks
    // for one, and then not a second time under the list.
    if (keys.warning) {
      band.append(element("div", "small risk", keys.warning), change);
    }
    if (keys.fold.open) {
      const grid = element("dl", "keys");
      for (const row of keys.rows) {
        const kind = row.unset ? "unset" : row.taken ? "risk" : "";
        grid.append(element("dt", kind, row.chord), element("dd", "", row.name));
      }
      band.append(grid);
      if (!keys.warning) {
        band.append(change);
      }
    }
    return band;
  }

  /**
   * The project's links at the foot of the panel - GitHub, Donate and About,
   * the palette's header links but Tools - in the order the module gives
   * them. In a panel as narrow as the palette at its narrowest the header has
   * no room for them, so they close the panel's content instead.
   */
  function linksBand(links, on) {
    const band = element("nav", "band links");
    for (const link of links) {
      const made = element("button", "link");
      made.type = "button";
      made.dataset.does = link.does;
      made.dataset.value = link.value;
      if (link.heart) {
        made.append(element("span", "heart"));
      }
      made.append(element("span", "", link.label));
      made.addEventListener("click", () => on(link.does, link.value));
      band.append(made);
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

  // ---- "Find a value" ----------------------------------------------------
  //
  // The program's value window drawn in the panel, in place of the panel while
  // it is open: its heading, the query line, the list and the keys it takes.
  // What the list holds, which row is selected and what a key does are the
  // module's - the program's own picker (`find.rs` in crates/nkb-web) - and
  // the view draws the rows as the program's list does (`list.slint`).
  //
  // The query line is not a text field, for the reason the program's is not
  // (`OBS-145`): a field pastes on its own, and the extension reads no
  // clipboard. It is a line that holds the keyboard, shows what was typed with
  // a caret after it, and hands every key to `on("find-key")`, which answers
  // whether the key was the window's.

  // Where the window stands in the document, so the query line can name the
  // list and its selected row: a number of its own at every drawing, because
  // the gallery draws many panels on one page.
  let findDrawings = 0;

  /**
   * One row of the list. A pack is its name over what it is for, read whole,
   * and so is the row of the length limit, over the limit it offers.
   * A value is its name over what it types: the panel is narrower than the
   * program's window, so what a value types has a line of its own, as it does
   * in the band of the next value, and so has the pack it was found in.
   */
  function findRow(spec, at, find, on, id) {
    // The kind is the row's data, not a class: the fold of the recent values
    // would otherwise take the look of the panel's fold buttons.
    const heading = spec.kind === "heading";
    const kinds = ["pick", heading ? "heading" : "", spec.selected ? "selected" : "",
      spec.enabled ? "" : "disabled"];
    const row = element("div", kinds.filter(Boolean).join(" "));
    row.id = id;
    row.dataset.kind = spec.kind;
    row.setAttribute("role", heading ? "presentation" : "option");
    if (!heading) {
      row.setAttribute("aria-selected", spec.selected ? "true" : "false");
    }
    if (!spec.enabled && !heading) {
      row.setAttribute("aria-disabled", "true");
    }
    if (spec.fold !== null) {
      row.setAttribute("aria-expanded", spec.fold ? "true" : "false");
    }
    // A row under another stands one step in from that row's name. A row of
    // the tree keeps the column of fold marks, mark or not, so every name of
    // one level starts in one column - and a click on the mark folds, while a
    // click on the rest of the row chooses.
    if (spec.child) {
      row.append(element("span", "lead indent"));
    } else if (spec.tree || spec.fold !== null) {
      const column = element("span", "lead folds");
      if (spec.fold !== null) {
        column.append(element("span", spec.fold ? "chevron" : "chevron closed"));
        column.addEventListener("click", (event) => {
          event.stopPropagation();
          on("find-toggle", at);
        });
      }
      row.append(column);
    }
    const named = element("div", "row line");
    named.append(line(heading ? "small muted grow" : "name grow", spec.title));
    if (spec.current) {
      named.append(pill({ text: find.current, tone: "accent" }));
    }
    if (spec.badge) {
      const tone = spec.badge.risky ? "risk" : spec.badge.current ? "accent" : undefined;
      named.append(pill({ text: spec.badge.text, tone }));
    }
    if (spec.key) {
      named.append(element("span", "mono small key", spec.key));
    }
    row.append(named);
    if (spec.kind === "value" && spec.detail) {
      const types = line("mono preview line", spec.detail);
      types.dir = "ltr";
      row.append(types);
    } else if ((spec.kind === "pack" || spec.kind === "limit") && spec.detail) {
      row.append(element("div", "small wrap line", spec.detail));
    }
    if (spec.aside) {
      row.append(line("small muted line", spec.aside));
    }
    if (spec.enabled && !heading) {
      row.addEventListener("click", () => on("find-click", at));
    }
    return row;
  }

  /** The modifiers the browser reports held, in the module's words. */
  function modifiersOf(event) {
    return [
      ...(event.ctrlKey ? ["control"] : []),
      ...(event.altKey ? ["alt"] : []),
      ...(event.metaKey ? ["meta"] : []),
    ];
  }

  /** The line the query is typed into, holding the keyboard. */
  function queryLine(find, on, list, selected) {
    const query = element("div", "query");
    query.tabIndex = 0;
    query.dataset.does = "find-key";
    query.dataset.value = "";
    query.setAttribute("role", "combobox");
    query.setAttribute("aria-label", find.prompt);
    query.setAttribute("aria-expanded", "true");
    query.setAttribute("aria-controls", list);
    if (selected) {
      query.setAttribute("aria-activedescendant", selected);
    }
    // No tooltip, as the program's query field has none: the text is the
    // tester's own, shown at its end where the next letter lands, and Edge
    // shows a tooltip on keyboard focus too, over the counter under the line
    // (`OBS-276`).
    // An empty line without the keyboard says how to give it the keyboard:
    // Firefox opens its sidebar on the window and leaves the keyboard in the
    // page. The style sheet shows it, so it follows the keyboard by itself.
    const typed = element("span", "typed", find.query);
    typed.dataset.wake = find.wake;
    query.append(typed, element("span", "caret"));
    query.addEventListener("keydown", (event) => {
      // A key that composes a character with the next one is the system's.
      if (event.isComposing) {
        return;
      }
      if (on("find-key", { key: event.key, modifiers: modifiersOf(event) }) === true) {
        event.preventDefault();
      }
    });
    return query;
  }

  /**
   * The head of a window drawn over the panel: its heading, and the button
   * that closes it, which hands on `does`.
   */
  function windowHead(heading, closeLabel, does, onClose) {
    const head = element("header", "chrome row");
    const close = element("button", "button close");
    close.type = "button";
    close.dataset.does = does;
    close.dataset.value = "";
    close.title = closeLabel;
    close.setAttribute("aria-label", closeLabel);
    close.addEventListener("click", onClose);
    head.append(line("title grow", heading), close);
    return head;
  }

  /** The keys a window takes, at its foot, and what stands beside them. */
  function hintBar(hints, ...beside) {
    const bar = element("footer", "hints");
    const keys = element("div", "hint-keys");
    for (const hint of hints) {
      const pair = element("span", "hint");
      pair.append(element("span", "mono key", hint.key), element("span", "", hint.does));
      keys.append(pair);
    }
    bar.append(keys, ...beside);
    return bar;
  }

  function finder(find, on) {
    const drawing = ++findDrawings;
    const list = "nkb-find-" + drawing;
    const rowId = (at) => list + "-" + at;
    const selected = find.rows.findIndex((row) => row.selected);
    const made = element("div", "finder");
    made.setAttribute("role", "dialog");
    made.setAttribute("aria-label", find.heading);
    const head = windowHead(find.heading, find.close, "find-close", () => on("find-close"));
    // The link to the pack folder window stands before the close button, as
    // the program's stands in the head of its value window.
    head.insertBefore(button(find.folder, on), head.lastChild);

    // A visible label above the line, not a placeholder in it: a placeholder
    // goes with the first letter, and with it the only words saying what the
    // line searches.
    const search = element("section", "band");
    const query = queryLine(find, on, list, selected >= 0 ? rowId(selected) : "");
    search.append(element("div", "small", find.prompt), query, facts("small muted", find.summary));

    const rows = element("div", "find-list");
    rows.id = list;
    rows.setAttribute("role", "listbox");
    rows.setAttribute("aria-label", find.heading);
    if (find.rows.length) {
      rows.append(...find.rows.map((row, at) => findRow(row, at, find, on, rowId(at))));
    } else {
      // An empty list says why: empty and silent looks the same as failed.
      rows.append(element("div", "body empty", find.empty));
    }

    const hints = hintBar(find.hints);

    // A click on the window anywhere but a button, a row or the line itself
    // leaves the keyboard on the query line, as a click on the program's
    // window does: there is nothing else in it to type into.
    made.addEventListener("mousedown", (event) => {
      if (!event.target.closest("button, .pick, .query")) {
        event.preventDefault();
        query.focus({ preventScroll: true });
      }
    });
    // Escape closes from anywhere in the window. The query line hands it to
    // the module with every other key.
    made.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && event.target !== query) {
        event.preventDefault();
        on("find-close");
      }
    });
    made.append(head, search, rows, hints);
    return made;
  }

  /**
   * The smallest move of the list that shows the whole of `row`: up to its top
   * when it is above the view, down to its bottom when below - the program's
   * list does the same, because a selection the tester cannot see is lost.
   */
  function reveal(list, row) {
    if (!row) {
      return;
    }
    if (row.offsetTop < list.scrollTop) {
      list.scrollTop = row.offsetTop;
    } else if (row.offsetTop + row.offsetHeight > list.scrollTop + list.clientHeight) {
      list.scrollTop = row.offsetTop + row.offsetHeight - list.clientHeight;
    }
  }

  /**
   * Draws "Find a value" in place of the panel. The list keeps where it was
   * scrolled to, and the keyboard stays on what had it - the query line,
   * unless the tester moved it to the close button.
   */
  function renderFind(root, find, on, kept) {
    const scrolled = root.querySelector(".find-list")?.scrollTop ?? 0;
    root.replaceChildren(finder(find, on));
    const list = root.querySelector(".find-list");
    list.scrollTop = scrolled;
    reveal(list, list.querySelector(".pick.selected"));
    const again = kept && [...root.querySelectorAll("[data-does]")].find(
      (made) => made.dataset.does === kept[0] && made.dataset.value === kept[1]);
    (again ?? root.querySelector(".query")).focus({ preventScroll: true });
  }

  // ---- "Length limit" ---------------------------------------------------
  //
  // The program's length limit window drawn in the panel as "Find a value" is,
  // opened from that window's row of the limit: the two numbers, the unit, the
  // values they give and the main action. What a key does and what the list
  // holds are the module's (`limit.rs` in crates/nkb-web), the layout is the
  // program's (`limit.slint`): the labels in a column of their own, the numbers
  // and the unit in the next.
  //
  // Each number is a line like the query line, for the same reason, and each
  // takes the keyboard on its own: Tab is the browser's, as it is the toolkit's
  // in the program's window. The line that gets the keyboard says so with a
  // click on its part, so the digits go where the keyboard is. An empty line
  // says nothing: the window opens from a choice made in the panel, so the
  // keyboard is the panel's already.

  /** The line of one number, holding the keyboard. */
  function numberLine(number, on) {
    const kinds = ["query", "number", number.keyboard ? "keyboard" : "", number.fault ? "fault" : ""];
    const made = element("div", kinds.filter(Boolean).join(" "));
    made.tabIndex = 0;
    made.dataset.does = "limit-key";
    made.dataset.value = number.part;
    made.setAttribute("role", "textbox");
    made.setAttribute("aria-label", number.label);
    if (number.fault) {
      made.setAttribute("aria-invalid", "true");
    }
    // No tooltip, for the query line's reason (`queryLine`).
    made.append(element("span", "typed", number.digits), element("span", "caret"));
    made.addEventListener("focus", () => {
      if (!number.keyboard) {
        on("limit-click", { part: number.part, at: 0 });
      }
    });
    made.addEventListener("keydown", (event) => {
      if (event.isComposing || event.key === "Tab") {
        return;
      }
      if (on("limit-key", { key: event.key, modifiers: modifiersOf(event) }) === true) {
        event.preventDefault();
      }
    });
    return made;
  }

  /** One value of the limit: its name, its length and the side it is on. */
  function limitRow(spec, at, on, id) {
    const row = element("div", spec.selected ? "pick selected" : "pick");
    row.id = id;
    row.setAttribute("role", "option");
    row.setAttribute("aria-selected", spec.selected ? "true" : "false");
    const named = element("div", "row line");
    named.append(line("name grow", spec.name));
    if (spec.length) {
      named.append(element("span", "small muted", spec.length));
    }
    named.append(pill({ text: spec.side, tone: spec.outside ? "risk" : undefined }));
    row.append(named);
    row.addEventListener("click", () => on("limit-click", { part: "row", at }));
    return row;
  }

  function limiter(limit, on) {
    const list = "nkb-limit-" + ++findDrawings;
    const made = element("div", "finder");
    made.setAttribute("role", "dialog");
    made.setAttribute("aria-label", limit.heading);
    const close = () => on("limit-click", { part: "close", at: 0 });
    const head = windowHead(limit.heading, limit.close, "limit-close", close);

    const form = element("section", "band form");
    for (const number of limit.numbers) {
      form.append(element("div", "small", number.label), numberLine(number, on));
    }
    const group = element("div", "switch");
    group.setAttribute("role", "radiogroup");
    group.setAttribute("aria-label", limit.unit);
    limit.units.forEach((unit, at) => {
      const option = button({ label: unit.label, does: "limit-unit", value: String(at), primary: unit.on },
        () => on("limit-click", { part: "unit", at }));
      option.setAttribute("role", "radio");
      option.setAttribute("aria-checked", unit.on ? "true" : "false");
      group.append(option);
    });
    // The account stays while it is empty, so the list starts on one line
    // whether the numbers make a limit or not.
    form.append(element("div", "small", limit.unit), group,
      line("small muted account", limit.account));
    const rows = element("div", "find-list limit-list");
    rows.id = list;
    rows.setAttribute("role", "listbox");
    rows.setAttribute("aria-label", limit.heading);
    if (limit.lines.length) {
      rows.append(...limit.lines.map((row, at) => limitRow(row, at, on, list + "-" + at)));
    } else {
      rows.append(element("div", "body empty", limit.empty));
    }

    // The main action stands in the window's corner, at the foot of the keys.
    const use = button({ label: limit.use, does: "limit-use", primary: true, enabled: limit.usable },
      () => on("limit-click", { part: "use", at: 0 }));
    const hints = hintBar(limit.hints, use);

    // A click anywhere but a button, a row or a number gives the keyboard
    // back to the number it was in, and Escape closes from anywhere.
    made.addEventListener("mousedown", (event) => {
      if (!event.target.closest("button, .pick, .query")) {
        event.preventDefault();
        made.querySelector(".query.keyboard")?.focus({ preventScroll: true });
      }
    });
    made.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && !event.target.closest(".query")) {
        event.preventDefault();
        close();
      }
    });
    made.append(head, form, rows, hints);
    return made;
  }

  /**
   * Draws the length limit window in place of the panel, as "Find a value" is
   * drawn: the list keeps where it was scrolled to, and the keyboard stays on
   * what had it, or goes to the number the digits go to.
   */
  function renderLimit(root, limit, on, kept) {
    const scrolled = root.querySelector(".limit-list")?.scrollTop ?? 0;
    root.replaceChildren(limiter(limit, on));
    const list = root.querySelector(".limit-list");
    list.scrollTop = scrolled;
    reveal(list, list.querySelector(".pick.selected"));
    const again = kept && [...root.querySelectorAll("[data-does]")].find(
      (made) => made.dataset.does === kept[0] && made.dataset.value === kept[1]);
    (again ?? root.querySelector(".query.keyboard")).focus({ preventScroll: true });
  }

  // ---- "Pack folder" ----------------------------------------------------
  //
  // The window of the tester's own packs, opened from the head of "Find a
  // value": where the imported copy comes from, what `nkb lint` says of each
  // of its packs that has something to say, and the two actions - import a
  // folder, the main one, and forget the packs. The module writes every word
  // (`folder.rs` in crates/nkb-web). The lines of `nkb lint` are monospaced
  // and wrap: in a panel a third of the width of a terminal, a line kept
  // whole showed its file and its code and hid what it says.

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
    const made = element("div", "finder");
    made.setAttribute("role", "dialog");
    made.setAttribute("aria-label", folder.heading);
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

    made.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        on("folder-close");
      }
    });
    made.append(head, about, packs, foot);
    return made;
  }

  /**
   * Draws the pack folder window in place of the panel: the list keeps where
   * it was scrolled to, and the keyboard stays on the button that had it, or
   * goes to the main action.
   */
  function renderFolder(root, folder, on, kept) {
    const scrolled = root.querySelector(".folder-list")?.scrollTop ?? 0;
    root.replaceChildren(folderWindow(folder, on));
    root.querySelector(".folder-list").scrollTop = scrolled;
    const again = kept && [...root.querySelectorAll("button")].find(
      (made) => made.dataset.does === kept[0] && made.dataset.value === kept[1]);
    (again ?? root.querySelector("button.primary")).focus({ preventScroll: true });
  }

  // ---- About -----------------------------------------------------------
  //
  // The program's About window drawn over the panel as "Find a value" is,
  // opened from the About link at the panel's foot: what the extension is,
  // its facts in a column of labels and a column of values, and the
  // licence's notices in the quiet role - the module writes every word and
  // every fact (`about.rs` in crates/nkb-web), the layout is the program's
  // (`about.slint`). Esc, the cross and Close close it.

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
    const made = element("div", "finder");
    made.setAttribute("role", "dialog");
    made.setAttribute("aria-label", about.heading);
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
    made.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        on("about-close");
      }
    });
    made.append(head, body, foot);
    return made;
  }

  /** Draws the About window in place of the panel, the keyboard on Close. */
  function renderAbout(root, about, on) {
    root.replaceChildren(aboutWindow(about, on));
    root.querySelector("button.primary").focus({ preventScroll: true });
  }

  /**
   * Draws `model` into `root` in place of what it held. `on(does, value)` hears
   * every click, and every key pressed in "Find a value" and in the length
   * limit window - for which it answers whether the key was the window's.
   *
   * @param {HTMLElement} root
   * @param {Model} model
   * @param {(does: string, value?: any) => boolean | void} on
   */
  function render(root, model, on) {
    const focused = root.ownerDocument.activeElement;
    let kept = focused && root.contains(focused) ? [focused.dataset.does, focused.dataset.value] : null;
    if (model.about) {
      renderAbout(root, model.about, on);
      return;
    }
    if (model.folder) {
      renderFolder(root, model.folder, on, kept);
      return;
    }
    if (model.limit) {
      renderLimit(root, model.limit, on, kept);
      return;
    }
    if (model.find) {
      renderFind(root, model.find, on, kept);
      return;
    }
    // The window closed: the keyboard goes back to the pack's name, which
    // opened it.
    if (kept && /^(find|limit|folder)-/.test(String(kept[0]))) {
      kept = [model.opens?.does, ""];
    }
    // The About window closed: the keyboard goes back to its link.
    if (kept && kept[0] === "about-close") {
      kept = ["about-open", ""];
    }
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
      bands.push(lastBand(model.last, model.keys, on));
    }
    if (model.choices.length) {
      bands.push(choicesBand(model.choices, on));
    }
    if (model.keys) {
      bands.push(keysBand(model.keys, on));
    }
    if (model.links?.length) {
      bands.push(linksBand(model.links, on));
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
