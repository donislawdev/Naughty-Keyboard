// How long a text is, as a person counts it and as programs do, and whether it fits a limit.
// Every number is the module's (crates/nkb-site/src/count.rs). This only draws them.

import { afterChange, unitsOf, verdict } from "./page.js";

export function characterCounter(tool, module, words) {
  const box = tool.querySelector("textarea");
  const limit = tool.querySelector('[name="limit"]');
  const longest = module.longest_counted_text();
  const part = (name) => tool.querySelector(name);
  limit.max = longest;

  function total(key, value) {
    const line = part(`[data-total="${key}"]`);
    line.querySelector("strong").textContent = value === null ? "\u2013" : words.number(value);
    line.querySelector("span").textContent = words.count(key, value ?? 0);
  }

  function drawTotals(answer) {
    total("tool_characters", answer && answer.counts.graphemes);
    total("tool_without_spaces", answer && answer.without_spaces);
    total("tool_words", answer && answer.words);
    total("tool_lines", answer && answer.lines);
    // A text of a script without spaces alone has no word to count, and a zero would say that
    // it has none.
    part('[data-total="tool_words"]').hidden = Boolean(answer?.unspaced && answer.words === 0);
    part('[data-note="unspaced"]').hidden = !answer?.unspaced;
    part('[data-note="hidden"]').hidden = !answer?.hidden;
    part('[data-note="hidden"] span').textContent = words.count("tool_found_hidden", answer?.hidden ?? 0);
  }

  function against(length, most) {
    const left = most - length;
    return left < 0 ? words.count("tool_too_many", -left) : words.count("tool_left", left);
  }

  function drawUnits(counts, most) {
    const asked = Boolean(counts) && most > 0;
    for (const cell of tool.querySelectorAll("[data-against]")) cell.hidden = !asked;
    for (const row of tool.querySelectorAll("[data-unit]")) {
      const length = counts ? counts[row.dataset.unit] : null;
      row.querySelector("[data-length]").textContent = counts ? words.number(length) : "\u2013";
      const cell = row.querySelector("[data-against]");
      cell.textContent = asked ? against(length, most) : "";
      cell.className = asked && length > most ? "over" : "";
    }
  }

  /** The limit asked for: null for none, and NaN for what is no whole number in range. */
  function limitAsked() {
    if (limit.value === "" && !limit.validity.badInput) return null;
    const most = Number(limit.value || Number.NaN);
    return Number.isInteger(most) && most >= 1 && most <= longest ? most : Number.NaN;
  }

  function judged(counts, most) {
    const lengths = Object.values(counts);
    if (lengths.every((length) => length <= most)) return ["good", "tool_limit_fits"];
    if (lengths.every((length) => length > most)) return ["bad", "tool_limit_over"];
    return ["bad", "tool_limit_depends"];
  }

  function draw() {
    // The box's own text and not what was pasted: a line end is one character in it, as it is
    // for `maxlength` and for the person who looks at it.
    const text = box.value;
    const answer = text.length > longest ? null : JSON.parse(module.counted(unitsOf(text)));
    const most = limitAsked();
    drawTotals(answer);
    drawUnits(answer?.counts, most);
    if (!answer) return verdict(tool, "bad", words.say("tool_count_too_long"));
    if (most === null) return verdict(tool, "waiting", words.say("tool_limit_none"));
    if (Number.isNaN(most)) return verdict(tool, "bad", words.say("tool_length_range", { limit: longest }));
    const [kind, said] = judged(answer.counts, most);
    return verdict(tool, kind, words.say(said));
  }

  const put = (text) => {
    box.value = text;
    draw();
    box.focus();
  };
  part('[data-do="example"]').addEventListener("click", () => put(words.say("tool_example_count")));
  part('[data-do="clear"]').addEventListener("click", () => put(""));
  afterChange([box, limit], draw);
}
