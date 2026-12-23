// The hidden characters of a text: how many, where, what each one is, and the text without
// them. What is hidden and what becomes of it is decided in the module
// (crates/nkb-core/src/hidden.rs). This only draws the answer.

import { afterChange, copies, made, readerOf, unitsOf, verdict } from "./page.js";

const ROWS = 5;

const MARK = { space: "replaced", "line-break": "replaced", "kept-emoji": "kept", "kept-script": "kept" };

export function hiddenCharacters(tool, module, words) {
  const box = tool.querySelector("textarea");
  const read = readerOf(box);
  const part = (name) => tool.querySelector(name);
  const button = (name) => tool.querySelector(`[data-do="${name}"]`);
  const limit = module.longest_text();
  let answer = null;

  function counts() {
    const said = [];
    if (answer.removed) said.push(words.count("tool_count_removed", answer.removed));
    if (answer.replaced) said.push(words.count("tool_count_replaced", answer.replaced));
    if (answer.kept) said.push(words.count("tool_count_kept", answer.kept));
    if (answer.leading_space) said.push(words.say("shape_leading_space"));
    if (answer.trailing_space) said.push(words.say("shape_trailing_space"));
    return said.map((text) => made("li", "", text));
  }

  function marked() {
    return answer.marked.map((piece) => {
      if (typeof piece === "string") return document.createTextNode(piece);
      const kind = answer.hidden[piece];
      const mark = made("span", `tool-mark ${MARK[kind.fate] ?? ""}`, kind.code_point);
      mark.title = kind.name;
      return mark;
    });
  }

  function rows(from, to) {
    return answer.hidden.slice(from, to).map((kind) => {
      const row = made("tr");
      const code = made("td");
      code.append(made("code", "", kind.code_point));
      const fate = words.say(`tool_fate_${kind.fate.replace("-", "_")}`);
      row.append(
        code,
        made("td", "", kind.name),
        made("td", "", words.number(kind.count)),
        made("td", "", words.number(kind.first)),
        made("td", "", fate),
      );
      return row;
    });
  }

  function messages() {
    return answer.messages.flatMap((message) => [
      made("p", "tool-note", words.count("tool_message_at", message.at)),
      made("div", "tool-sample", message.text),
    ]);
  }

  function draw() {
    const text = read();
    answer = null;
    part(".tool-result").hidden = true;
    button("copy").hidden = true;
    part(".counts").replaceChildren();
    if (text === "") return verdict(tool, "waiting", words.say("tool_empty_hidden"));
    if (text.length > limit) {
      return verdict(tool, "bad", words.count("tool_too_long", text.length, { limit }));
    }
    answer = JSON.parse(module.inspected(unitsOf(text)));
    const found = answer.removed + answer.replaced + answer.kept;
    const changed = answer.removed + answer.replaced > 0;
    verdict(
      tool,
      changed ? "bad" : "good",
      found ? words.count("tool_found_hidden", found) : words.say("tool_none_hidden"),
    );
    part(".counts").replaceChildren(...counts());
    if (!found) return undefined;
    part(".tool-messages").hidden = answer.messages.length === 0;
    part(".tool-messages .tool-list").replaceChildren(...messages());
    part(".tool-marked").replaceChildren(...marked());
    part(".tool-not-drawn").hidden = answer.not_drawn === 0;
    part(".tool-not-drawn").textContent = words.count("tool_not_drawn", answer.not_drawn);
    part("tbody").replaceChildren(...rows(0, ROWS));
    const more = answer.hidden.length - ROWS;
    button("more").hidden = more <= 0;
    button("more").textContent = words.count("tool_more_rows", Math.max(more, 0));
    part(".tool-clean").textContent = answer.cleaned;
    button("copy").hidden = !changed;
    part(".tool-result").hidden = false;
    return undefined;
  }

  const put = (text) => {
    box.value = text;
    draw();
    box.focus();
  };
  button("example").addEventListener("click", () => put(words.say("tool_example_hidden")));
  button("clear").addEventListener("click", () => put(""));
  button("more").addEventListener("click", () => {
    part("tbody").append(...rows(ROWS));
    button("more").hidden = true;
  });
  copies(button("copy"), () => answer.cleaned, words, part(".tool-clean"));
  afterChange([box], draw);
}
