// The bands of the panel, from the pack's name at its top to the status line at
// its bottom: what each shows of the model, and what each hands on.

import { button, element, facts, fold, line, pill, pills, sample } from "./parts.js";

export function header(model, on) {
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

export function nextBand(next, on) {
  const band = element("section", "band");
  const top = element("div", "row");
  top.append(element("div", "small grow", next.heading), button(next.back, on), button(next.skip, on));
  band.append(top);
  if (next.value) {
    band.append(...nextValue(next.value, on));
  }
  for (const said of next.lines) {
    band.append(element("div", "small", said));
  }
  return band;
}

/** The value the next press sends: its name with its Copy, and what it is. */
function nextValue(value, on) {
  // The name keeps the row with its button, and the pills stand under it:
  // in a narrow panel a pill beside the name would leave it a few letters.
  const named = element("div", "row");
  named.append(line("name grow", value.name), button(value.copy, on));
  const made = [named];
  if (value.pills.length) {
    made.push(pills(value.pills));
  }
  made.push(sample(value.preview), ...value.facts.map((fact) => facts("small", fact)));
  if (value.breaks) {
    const breaks = element("div", "small breaks", value.breaks);
    breaks.title = value.breaks;
    made.push(breaks);
  }
  return made;
}

/** The line that offers the check of a whole form, and its button. */
export function formBand(form, on) {
  const band = element("section", "band");
  const row = element("div", "row");
  row.append(element("div", "small grow", form.text), button(form.open, on));
  band.append(row);
  return band;
}

export function lastBand(last, keys, on) {
  const band = element("section", "band");
  band.append(fold(last.fold, on, ...(last.copy && last.value ? [button(last.copy, on)] : [])));
  const value = last.value;
  if (!value) {
    band.append(...nothingSent(last, keys, on));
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
    band.append(whatTheFieldKept(value.kept));
  }
  if (last.report) {
    band.append(fold(last.report.fold, on, button(last.report.copy, on)));
    if (last.report.fold.open) {
      band.append(element("pre", "report", last.report.text));
    }
  }
  return band;
}

/** What the band says before the first value goes out. */
function nothingSent(last, keys, on) {
  // Where the sentence asks for a shortcut, it is the next step and not
  // context, so it is not dimmed, and the way to the browser's page of
  // shortcuts stands right under it - the same button as the one at the
  // foot of the panel (`UX-GUI-107`).
  const made = [element("div", last.asks ? "small" : "small muted", last.empty)];
  if (last.asks && keys) {
    const ask = element("div", "row");
    ask.append(button(keys.change, on));
    made.push(ask);
  }
  return made;
}

/** What the field kept of the value, and what the page says of the field. */
function whatTheFieldKept(kept) {
  const made = element("div", "kept");
  const verdict = element("div", "row");
  verdict.append(pill(kept.pill), element("div", "grow body", kept.sentence));
  made.append(verdict);
  for (const note of kept.notes) {
    made.append(element("div", "small", note));
  }
  // What the page says of the field, and when that was read.
  if (kept.page) {
    made.append(element("div", "small", kept.page));
  }
  return made;
}

export function choicesBand(choices, on) {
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

export function keysBand(keys, on) {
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
      grid.append(element("dt", chordKind(row), row.chord), element("dd", "", row.name));
    }
    band.append(grid);
    if (!keys.warning) {
      band.append(change);
    }
  }
  return band;
}

/** How a shortcut is drawn: with no keys, with keys the browser takes, or as it is. */
function chordKind(row) {
  if (row.unset) {
    return "unset";
  }
  return row.taken ? "risk" : "";
}

/**
 * The links at the foot of the panel - GitHub, Donate, Tools and About, the
 * palette's header links - in the order the module gives them. In a panel as narrow as the palette at its narrowest the header has
 * no room for them, so they close the panel's content instead.
 */
export function linksBand(links, on) {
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

export function statusBand(said, on) {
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
