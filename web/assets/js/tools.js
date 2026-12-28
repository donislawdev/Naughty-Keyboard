// The tools on the website's pages. One script for all of them: it starts the module
// (crates/nkb-site) and hands it to the tool the page holds.

import start, * as module from "./module/nkb_site.js";
import text from "./module/bytes.js";
import { characterCounter } from "./tools/character-counter.js";
import { hiddenCharacters } from "./tools/hidden-characters.js";
import { textOfLength } from "./tools/text-of-length.js";
import { twoTexts } from "./tools/two-texts.js";
import { wordsOf } from "./tools/words.js";

const TOOLS = {
  "character-counter": characterCounter,
  "hidden-characters": hiddenCharacters,
  "text-of-length": textOfLength,
  "two-texts": twoTexts,
};

for (const tool of document.querySelectorAll("[data-tool]")) {
  const words = wordsOf(tool);
  try {
    // The module travels inside this script, because the page forbids every connection.
    await start({ module_or_path: Uint8Array.from(atob(text), (one) => one.charCodeAt(0)) });
    TOOLS[tool.dataset.tool](tool, module, words);
  } catch (error) {
    const verdict = tool.querySelector(".tool-verdict");
    verdict.textContent = words.say("tool_broken");
    verdict.className = "tool-verdict bad";
    throw error;
  }
}
