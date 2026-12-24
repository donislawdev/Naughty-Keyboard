// What every tool does with the page: reads a box, makes elements, copies a text.

/** An element with a class and a text. A text only ever enters the page this way. */
export function made(tag, className, text) {
  const element = document.createElement(tag);
  if (className) element.className = className;
  if (text !== undefined) element.textContent = text;
  return element;
}

/** The code units of a string, one number each, as the module takes a text. */
export function unitsOf(text) {
  const units = new Uint16Array(text.length);
  for (let at = 0; at < text.length; at += 1) units[at] = text.charCodeAt(at);
  return units;
}

/**
 * The text of a box as it was pasted.
 *
 * A box turns every kind of line end into a line feed, so a tool that asked the box would
 * show a text nobody pasted. While the box shows exactly what one paste left in it, the
 * text is the paste's. A paste that puts nothing in the box, such as a picture, is followed
 * by no input of its own, so the next key must not be taken for it. A paste that names no
 * text is not taken either, whatever it leaves in the box.
 */
export function readerOf(box) {
  let pasted = null;
  let coming = null;
  box.addEventListener("paste", (event) => {
    const whole = box.selectionStart === 0 && box.selectionEnd === box.value.length;
    coming = (whole && event.clipboardData?.getData("text/plain")) || null;
  });
  box.addEventListener("input", (event) => {
    if (coming !== null && event.inputType === "insertFromPaste") {
      pasted = { text: coming, shown: box.value };
    }
    coming = null;
  });
  return () => (pasted !== null && pasted.shown === box.value ? pasted.text : box.value);
}

// A text this long takes the module long enough to be felt between two keys, so the
// answer waits until the typing stops.
const LONG = 20_000;
const PAUSE = 200;

/** Runs `answer` after every change of the boxes, once for changes that come together. */
export function afterChange(boxes, answer) {
  let waiting = 0;
  const soon = () => {
    clearTimeout(waiting);
    const long = boxes.some((box) => box.value.length > LONG);
    waiting = setTimeout(answer, long ? PAUSE : 0);
  };
  for (const box of boxes) box.addEventListener("input", soon);
  answer();
  return soon;
}

const SAID_FOR = 2000;

/** Makes `button` copy what `text` gives, and say whether it did. */
export function copies(button, text, words, shown) {
  const label = button.textContent;
  let back = 0;
  button.addEventListener("click", async () => {
    clearTimeout(back);
    try {
      await navigator.clipboard.writeText(text());
      button.textContent = words.say("tool_copied");
    } catch {
      getSelection().selectAllChildren(shown);
      button.textContent = words.say("tool_copy_refused");
    }
    back = setTimeout(() => (button.textContent = label), SAID_FOR);
  });
}

/** How long a text is in the four units a limit is counted in, as the site shows it. */
export function sizes(counts, words) {
  const units = [
    ["tool_characters", counts.graphemes],
    ["code_points", counts.code_points],
    ["bytes", counts.bytes],
    ["utf16_units", counts.utf16],
  ];
  return units.map(([key, value]) => {
    const line = made("li");
    line.append(made("strong", "", words.number(value)), ` ${words.count(key, value)}`);
    return line;
  });
}

/** Puts a sentence in the verdict line: "good", "bad" or "waiting". */
export function verdict(tool, kind, text) {
  const line = tool.querySelector(".tool-verdict");
  line.className = `tool-verdict ${kind}`;
  line.textContent = text;
}
