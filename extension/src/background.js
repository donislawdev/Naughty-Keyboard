// The extension's background: a service worker in Chrome, an event page in
// Firefox. It hears the tester's shortcuts and acts in the tab they were pressed
// in, and nowhere else.
//
// Access to a page comes from the press alone (the `activeTab` permission). The
// shortcut grants the page in front and the frames of its own origin, and the
// grant ends when the tab goes to another page. A click in the side panel grants
// nothing (measured in both browsers on 2026-12-02), so the panel can only act
// on a page where a shortcut was pressed first.

"use strict";

const ext = globalThis.browser ?? globalThis.chrome;

// The files the extension puts into a page, in this order: the bridge that
// wasm-bindgen writes for the module, the field adapter, then the script that
// drives the two. All run in the extension's own world beside the page, never
// in the page's.
const PAGE_FILES = ["nkb_web.js", "field.js", "content.js"];

/** Whether the extension's scripts already run in the tab's top frame. */
async function loaded(tabId) {
  const [first] = await ext.scripting.executeScript({
    target: { tabId },
    func: () => typeof globalThis.nkbField === "object",
  });
  return first?.result === true;
}

/**
 * Puts the scripts into the tab once. A second copy of the bridge would stop
 * at its first line, which declares a name the first copy holds, so the tab
 * is asked first.
 */
async function ensureLoaded(tabId) {
  if (!(await loaded(tabId))) {
    await ext.scripting.executeScript({ target: { tabId }, files: PAGE_FILES });
  }
}

/** Types the first value of the first built-in pack into the focused field. */
async function typeValue(tabId) {
  await ensureLoaded(tabId);
  const [first] = await ext.scripting.executeScript({
    target: { tabId },
    func: () => globalThis.nkbField.typeFirstValue(),
  });
  return first?.result ?? { refused: "no-answer" };
}

/**
 * What happened, kept for the panel in the memory of this browser session
 * only: the verdict on what the field kept, with lengths, and what the page
 * declares about that one field. Never the value, never what the field holds,
 * and never the page's address - only a frame the extension could not enter
 * is named by its origin, which the tester needs to let the extension in.
 */
async function remember(outcome) {
  await ext.storage.session.set({ lastOutcome: outcome });
}

/**
 * The tab the shortcut was pressed in. Both browsers hand it to the listener,
 * and the tab in front of the window in front is the same tab where one does
 * not.
 */
async function pressedIn(tab) {
  if (tab?.id !== undefined) {
    return tab.id;
  }
  const [front] = await ext.tabs.query({ active: true, lastFocusedWindow: true });
  return front?.id;
}

async function onCommand(command, tab) {
  const tabId = await pressedIn(tab);
  if (tabId === undefined) {
    await remember({ refused: "no-tab" });
    return;
  }
  if (command !== "next-value") {
    await remember({ refused: "not-yet", command });
    return;
  }
  try {
    await remember(await typeValue(tabId));
  } catch (error) {
    // A page the browser keeps from every extension (its own pages, the store)
    // ends here, and so does a page whose grant has gone.
    await remember({ refused: "no-access", detail: String(error?.message ?? error) });
  }
}

ext.commands.onCommand.addListener(onCommand);

// The toolbar button opens the panel. Chrome does it itself when asked once,
// Firefox opens its sidebar from the button's click.
if (ext.sidePanel?.setPanelBehavior) {
  ext.sidePanel.setPanelBehavior({ openPanelOnActionClick: true }).catch(() => {});
} else if (ext.sidebarAction?.toggle) {
  ext.action.onClicked.addListener(() => ext.sidebarAction.toggle());
}
