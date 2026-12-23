// A text of an exact length. The module makes it as the program makes the values of a
// length limit (crates/nkb-core/src/boundary).

import { afterChange, copies, sizes, verdict } from "./page.js";

export function textOfLength(tool, module, words) {
  const [length, unit, fill] = ["length", "unit", "fill"].map((name) =>
    tool.querySelector(`[name="${name}"]`),
  );
  const sample = tool.querySelector(".tool-made");
  const copy = tool.querySelector('[data-do="copy"]');
  const line = tool.querySelector(".tool-verdict");
  const limit = module.longest_made_text();
  length.max = limit;
  let text = "";

  function draw() {
    const asked = Number(length.value);
    const fits = length.value !== "" && Number.isInteger(asked) && asked >= 1 && asked <= limit;
    const answer = fits ? module.text_of_length(asked, unit.value, fill.value) : "";
    const made = answer === "" ? null : JSON.parse(answer);
    text = made?.text ?? "";
    sample.textContent = text;
    sample.hidden = copy.hidden = made === null;
    line.hidden = made !== null;
    tool.querySelector(".counts").replaceChildren(...(made ? sizes(made.counts, words) : []));
    if (made === null) {
      const why = fits ? words.say("tool_length_impossible") : words.say("tool_length_range", { limit });
      verdict(tool, "bad", why);
    }
  }

  copies(copy, () => text, words, sample);
  afterChange([length, unit, fill], draw);
}
