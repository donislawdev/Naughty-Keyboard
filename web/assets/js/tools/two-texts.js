// Whether two texts are the same, and every character that differs. The answer is the
// module's (crates/nkb-core/src/compare.rs), as nkb tool compare gives it.

import { afterChange, made, readerOf, sizes, unitsOf, verdict } from "./page.js";

// A page with more rows than this is slow to draw and nobody reads it to the end.
const PLACES = 100;
const CHARACTERS = 20;

export function twoTexts(tool, module, words) {
  const boxes = [...tool.querySelectorAll("textarea")];
  const readers = boxes.map(readerOf);
  const part = (name) => tool.querySelector(name);
  const limit = module.longest_text();

  function character(row) {
    const line = made("div", "tool-character");
    if (row.character) line.append(made("span", "tool-shown", row.character));
    line.append(
      made("code", "", row.code_point ?? ""),
      made("span", "", row.name),
      made("span", "tool-note", words.say("tool_place", { n: row.position })),
    );
    return line;
  }

  function cell(rows) {
    const place = made("td");
    if (rows.length === 0) place.append(made("span", "tool-note", words.say("tool_nothing_here")));
    place.append(...rows.slice(0, CHARACTERS).map(character));
    if (rows.length > CHARACTERS) place.append(made("span", "tool-note", "\u2026"));
    return place;
  }

  function drawChanges(changes) {
    part("tbody").replaceChildren(
      ...changes.slice(0, PLACES).map((change) => {
        const row = made("tr");
        row.append(cell(change.first), cell(change.second));
        return row;
      }),
    );
    const more = changes.length - PLACES;
    part('[data-note="more"]').textContent = more > 0 ? words.count("tool_more_changes", more) : "";
    part(".tool-result").hidden = changes.length === 0;
  }

  function draw() {
    const texts = readers.map((read) => read());
    const start = part('[data-note="start"]');
    start.textContent = "";
    part(".tool-result").hidden = true;
    for (const list of tool.querySelectorAll("[data-of]")) list.replaceChildren();
    if (texts.some((text) => text === "")) {
      return verdict(tool, "waiting", words.say("tool_empty_compare"));
    }
    const long = texts.find((text) => text.length > limit);
    if (long !== undefined) {
      return verdict(tool, "bad", words.count("tool_too_long", long.length, { limit }));
    }
    const answer = JSON.parse(module.compared(...texts.map(unitsOf)));
    for (const list of tool.querySelectorAll("[data-of]")) {
      list.replaceChildren(...sizes(answer[list.dataset.of], words));
    }
    const same = answer.verdict === "identical";
    const said = words.say(`tool_verdict_${answer.verdict.replaceAll("-", "_")}`);
    verdict(tool, same ? "good" : "bad", said);
    if (same) return undefined;
    if (answer.changes === null) start.textContent = words.say("tool_too_different");
    else if (answer.same_start) start.textContent = words.count("tool_same_start", answer.same_start);
    if (answer.changes) drawChanges(answer.changes);
    return undefined;
  }

  const put = (first, second) => {
    boxes[0].value = first;
    boxes[1].value = second;
    draw();
    boxes[0].focus();
  };
  part('[data-do="example"]').addEventListener("click", () =>
    put(words.say("tool_example_first"), words.say("tool_example_second")),
  );
  part('[data-do="clear"]').addEventListener("click", () => put("", ""));
  afterChange(boxes, draw);
}
