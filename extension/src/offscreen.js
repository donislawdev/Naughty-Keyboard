// Chrome's page with no window, made for one copy of the report block and
// closed after it (background.js). It writes the clipboard the one way such a
// page can: a text selected and the browser's copy command, which the
// `clipboardWrite` permission allows without a click. The clipboard's own
// `writeText` refuses here, since the page never has the focus (measured on
// 2026-12-03).

"use strict";

chrome.runtime.onMessage.addListener((message, sender, answer) => {
  if (sender.id !== chrome.runtime.id || typeof message?.clipboard !== "string") {
    return false;
  }
  const area = document.createElement("textarea");
  area.value = message.clipboard;
  document.body.append(area);
  area.select();
  try {
    answer({ copied: document.execCommand("copy") === true, detail: "" });
  } catch (error) {
    answer({ copied: false, detail: String(error?.message ?? error) });
  } finally {
    area.remove();
  }
  return false;
});
