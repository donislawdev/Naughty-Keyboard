// The extension's background: a service worker in Chrome, an event page in
// Firefox. It hears the tester's shortcuts and the clicks of the side panel,
// runs each press once, and is the one place that writes what the extension
// keeps.
//
// Access to a page comes from the press alone (the `activeTab` permission). The
// shortcut grants the page in front and the frames of its own origin, and the
// grant ends when the tab goes to another page. A click in the side panel grants
// nothing (measured in both browsers on 2026-12-02), so the panel walks the pack
// and copies, and only a shortcut types.
//
// What the extension keeps is three texts the module writes and reads
// (crates/nkb-web/src/state.rs and imported.rs). The settings - the pack, and
// how each value meets the field - and the copy of a folder of the tester's own
// packs, when one is imported, stay in the extension's storage. The session -
// the place in the pack, the value that went out last with what the field
// kept, and what the last press said - and the last check of a form stay in
// the memory of this browser session only. Both name the page by its address
// without query, fragment or credentials, for the text of a ticket, and
// neither holds what a field holds.

"use strict";

// Chrome runs the background as one worker file, which loads the module's
// bridge itself. Firefox loads the bridge before this file (manifest.json).
if (typeof importScripts === "function") {
  importScripts("nkb_web.js");
}

const ext = globalThis.browser ?? globalThis.chrome;

// The files the extension puts into a page, in this order: the bridge that
// wasm-bindgen writes for the module, the field adapter, the form adapter that
// builds on it, then the script that drives them. All run in the extension's
// own world beside the page, never in the page's.
const PAGE_FILES = ["nkb_web.js", "field.js", "form.js", "content.js"];

// The module's file, part of the extension.
const MODULE_FILE = "nkb_web_bg.wasm";

// A day of the calendar in milliseconds: the module counts days in UTC from
// 1970-01-01, as the program does.
const DAY_MS = 86400000;

// Where each text is kept, and under which key.
const SETTINGS = "settings";
const SESSION = "session";
const PACKS = "packs";

let module = null;

/** The module, compiled once while the background runs. */
function loadModule() {
  module ??= fetch(ext.runtime.getURL(MODULE_FILE))
    .then((response) => response.arrayBuffer())
    .then((bytes) => wasm_bindgen({ module_or_path: bytes }))
    .then(() => wasm_bindgen)
    .catch((error) => {
      module = null;
      throw error;
    });
  return module;
}

function today() {
  return Math.floor(Date.now() / DAY_MS);
}

// The copy of the tester's folder, read once while the background runs: it
// is the largest text the extension keeps, and only this file changes it.
let packsRead = null;

function packsKept() {
  packsRead ??= ext.storage.local.get(PACKS).then((local) => local[PACKS] ?? "", (error) => {
    packsRead = null;
    throw error;
  });
  return packsRead;
}

/** The settings, the copy of the folder and the session as the extension
 *  keeps them: an empty text for one not kept yet, which the module reads as
 *  the defaults - and as no folder imported. */
async function kept() {
  const [local, packs, session] = await Promise.all([
    ext.storage.local.get(SETTINGS),
    packsKept(),
    ext.storage.session.get(SESSION),
  ]);
  return { settings: local[SETTINGS] ?? "", packs, session: session[SESSION] ?? "" };
}

/** The three texts as the module takes them: one array, in the order of
 *  `texts` in crates/nkb-web/src/lib.rs. */
function inOrder({ settings, packs, session }) {
  return [settings, packs, session];
}

async function keepSession(session) {
  await ext.storage.session.set({ [SESSION]: session });
}

/**
 * Keeps what a press left: the session, or - for a press that changed what
 * the extension remembers, a step to another pack - the settings and the
 * session together.
 */
async function keepLeft(left) {
  if (typeof left === "string") {
    await keepSession(left);
    return;
  }
  await Promise.all([
    ext.storage.local.set({ [SETTINGS]: left.settings }),
    keepSession(left.session),
  ]);
}

/**
 * The page as the report block names it: its address without the query and
 * the fragment, which may hold what the tester typed, and without a name and
 * password. Nothing where the browser gives no address, and only the scheme of
 * an address that is the page's whole content.
 */
function pageOf(address) {
  try {
    const url = new URL(address);
    if (url.protocol === "data:") {
      return url.protocol;
    }
    url.username = "";
    url.password = "";
    url.search = "";
    url.hash = "";
    return url.href;
  } catch {
    return "";
  }
}

let browserName = null;

/**
 * The browser and its major version, as the report block names them -
 * `Firefox 161`, `Microsoft Edge 158` - from the browser's own words about
 * itself, never from a page. Read once. Empty where the browser does not say.
 */
function browserNamed() {
  browserName ??= (async () => {
    try {
      if (ext.runtime.getBrowserInfo) {
        const info = await ext.runtime.getBrowserInfo();
        return `${info.name} ${String(info.version).split(".")[0]}`;
      }
      // Chromium lists a made-up brand to keep sites from trusting the list
      // ("Not A Brand", spelled a different way in each version), and every
      // browser built on it lists Chromium too: the one left is its own.
      const brands = (navigator.userAgentData?.brands ?? [])
        .filter((each) => !/not.?a.?brand/i.test(each.brand));
      const own = brands.find((each) => each.brand !== "Chromium") ?? brands[0];
      return own ? `${own.brand} ${own.version}` : "";
    } catch {
      return "";
    }
  })();
  return browserName;
}

/**
 * The tab the shortcut was pressed in. Both browsers hand it to the listener,
 * and the tab in front of the window in front is the same tab where one does
 * not.
 */
async function pressedIn(tab) {
  if (tab?.id !== undefined) {
    return tab;
  }
  const [front] = await ext.tabs.query({ active: true, lastFocusedWindow: true });
  return front;
}

// How long a page may take to answer a press before the extension goes on
// without it: as long as the program waits for a window before it says that the
// window does not answer (`D95`). A page that hangs on the value just typed, or
// that shows a message and waits for a click, never answers at all, and before
// this limit it held every later press as well, in every tab.
const PAGE_WAIT_MS = 5000;

// How long a page may take to answer a question the press can do without: what
// it says of the field now, which rule the field declares. The panel waits as
// long before it copies the report block (panel.js).
const QUESTION_WAIT_MS = 1000;

/** What `inTime` gives for an answer that did not come in time. */
const NO_ANSWER = Symbol("no-answer");

/** What `answer` gives, or `NO_ANSWER` once `ms` milliseconds passed without
 *  it. What was asked still runs: only the waiting ends. */
function inTime(answer, ms) {
  let timer;
  const late = new Promise((resolve) => {
    timer = setTimeout(resolve, ms, NO_ANSWER);
  });
  return Promise.race([answer, late]).finally(() => clearTimeout(timer));
}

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

/** Runs `func` with `args` in the tab, where the extension's scripts already
 *  are, and gives what it answered. Each `func` only calls the scripts. */
async function inTab(tabId, func, args) {
  const [first] = await ext.scripting.executeScript({ target: { tabId }, func, args });
  return first?.result;
}

/**
 * A press of a shortcut that types: run in the tab, beside the field. A page
 * the browser keeps from every extension (its own pages, the store) ends in
 * the refusal, and so does a page whose grant has gone.
 *
 * The page is asked in two steps, because the two silences differ. One that
 * does not answer before the press is asked for got no value, and the press is
 * never sent, so nothing is typed when it wakes up. One that goes silent after
 * that has most likely got the value: it is kept as sent, with no answer.
 */
async function typedIn(nkb, texts, action, tab) {
  const front = await pressedIn(tab);
  if (front?.id === undefined) {
    return nkb.refused(texts.session, "no-tab", "");
  }
  let at;
  try {
    const address = front.url ?? (await ext.tabs.get(front.id)).url ?? "";
    at = [pageOf(address), await browserNamed()];
    if (await inTime(ensureLoaded(front.id), PAGE_WAIT_MS) === NO_ANSWER) {
      return nkb.refused(texts.session, "page-silent", "");
    }
  } catch (error) {
    return nkb.refused(texts.session, "no-access", String(error?.message ?? error));
  }
  return pressedOnPage(nkb, front.id, [inOrder(texts), action, at, today()]);
}

/**
 * The press on the page of the tab `tabId`, where the extension's scripts
 * already are: the session it leaves. `given` is what the module's press
 * takes, without the field. A page that closed under the press or
 * answers nothing leaves the value as sent, with no answer (`press_unanswered`
 * in crates/nkb-web), and an answer that comes later is kept then.
 */
async function pressedOnPage(nkb, tabId, given) {
  const press = inTab(tabId, (...all) => globalThis.nkbField.press(...all), given);
  const answer = await inTime(press, PAGE_WAIT_MS).catch(() => undefined);
  if (typeof answer?.session === "string") {
    typedOn(tabId, answer);
    return answer.session;
  }
  if (typeof answer?.refused === "string") {
    return nkb.refused(given[0][2], answer.refused, answer.detail ?? "");
  }
  const left = nkb.press_unanswered(...given);
  if (answer === NO_ANSWER) {
    press.then((late) => lateAnswerKept(tabId, left, late)).catch(() => {});
  }
  return left;
}

/** Remembers the tab a value went into, and asks its page again soon. */
function typedOn(tabId, answer) {
  if (answer.typed === true) {
    typedTab = tabId;
    askLater(tabId);
  }
}

/** Keeps what the page of the tab `tabId` answered after the wait for it had
 *  ended, in the place of `left`, the session kept without an answer. */
function lateAnswerKept(tabId, left, late) {
  return inTurn(async () => {
    if (typeof late?.session !== "string") {
      return;
    }
    const nkb = await loadModule();
    const { session } = await kept();
    const now = nkb.late_answer_kept(session, left, late.session);
    if (now !== undefined) {
      await keepSession(now);
      typedOn(tabId, late);
    }
  });
}

// How long after a value goes in the page is asked again what it says of the
// field: time for a check a page runs after a short pause in the typing, and
// still before the tester looks at the panel.
const PAGE_ANSWER_MS = 500;

// The tab the last value went into, while the background runs: the page asked
// again what it says of its field. A background that ended has forgotten it,
// and then the tab in front is asked.
let typedTab;

/**
 * The session `session` with what the page in the tab `tabId` says now of
 * the field the last value there went into (`pageAnswer` in content.js), kept
 * only where that value is still the last that went out (`answer_kept` in
 * crates/nkb-web) - or `session` as it was. Only a page whose scripts already
 * run is asked: none are put into a page to ask it, and a page the extension
 * may no longer reach, or one that does not answer in time, answers nothing.
 */
async function pageAnswered(nkb, tabId, session) {
  if (tabId === undefined) {
    return session;
  }
  try {
    const answered = await inTime(inTab(tabId, () => globalThis.nkbField?.pageAnswer(), []),
      QUESTION_WAIT_MS);
    return typeof answered === "string" ? nkb.answer_kept(session, answered) ?? session : session;
  } catch {
    return session;
  }
}

/** The tab to ask what the page says: the one the last value went into, or
 *  the one in front where the background has forgotten it. */
async function answeringTab() {
  if (typedTab !== undefined) {
    return typedTab;
  }
  return (await pressedIn(undefined))?.id;
}

/** The session with what the page says now, kept: in turn with the presses. */
function answerKept(tabId) {
  return inTurn(async () => {
    const nkb = await loadModule();
    const { session } = await kept();
    const answered = await pageAnswered(nkb, tabId, session);
    if (answered !== session) {
      await keepSession(answered);
    }
    return answered;
  });
}

/** Asks the page in the tab `tabId` again a moment after a value went in. */
function askLater(tabId) {
  setTimeout(() => {
    answerKept(tabId).catch((error) => console.error("Naughty Keyboard:", error));
  }, PAGE_ANSWER_MS);
}

// Chrome's page with no window that writes the clipboard (offscreen.html).
const OFFSCREEN_PAGE = "offscreen.html";

/**
 * Puts `text` on the clipboard from a page of the extension's own, never from
 * the page the tester pressed in: that one names no clipboard at all when it
 * is not a secure context (a plain `http` address other than the machine's
 * own), and the extension's pages always are. Firefox's background is such a
 * page and writes it there. Chrome's worker has no clipboard, and a document
 * with no window has one only through `execCommand`, with the
 * `clipboardWrite` permission. Measured in both browsers on Linux on
 * 2026-12-03 (tools/sondy/rozszerzenie/schowek-panel.py). The words of a
 * refusal, or nothing when the text went there.
 */
async function toClipboard(text) {
  if (!ext.offscreen) {
    try {
      await navigator.clipboard.writeText(text);
      return "";
    } catch (error) {
      return String(error?.message ?? error);
    }
  }
  try {
    await ext.offscreen.createDocument({
      url: OFFSCREEN_PAGE,
      reasons: ["CLIPBOARD"],
      justification: ext.i18n.getMessage("offscreenWhy"),
    });
    const answer = await ext.runtime.sendMessage({ clipboard: text });
    return answer?.copied ? "" : answer?.detail || ext.i18n.getMessage("copyRefused");
  } catch (error) {
    return String(error?.message ?? error);
  } finally {
    await ext.offscreen.closeDocument().catch(() => {});
  }
}

/**
 * A press of "copy report block": what the module's press says - copied, or
 * nothing went out yet - with the block on the clipboard, and in it what the
 * page says of the field now: a page that checks a field when the focus leaves
 * it answers only then. Where the browser refuses, its words are said.
 */
async function reportCopied(nkb, texts) {
  const answered = await pageAnswered(nkb, await answeringTab(), texts.session);
  const said = nkb.press_in_panel(inOrder({ ...texts, session: answered }), "copy-report",
    today());
  const { os } = await ext.runtime.getPlatformInfo();
  const text = nkb.report_to_copy(answered, os);
  if (text === undefined) {
    return said;
  }
  const failed = await toClipboard(text);
  return failed ? nkb.report_failed(said, failed) : said;
}

/**
 * What one press of the shortcut `action` leaves, from the tab `tab`: the
 * session, or the settings and the session of a step to another pack.
 */
async function pressed(nkb, texts, action, tab) {
  if (action === "copy-report") {
    return reportCopied(nkb, texts);
  }
  if (nkb.types_a_value(action)) {
    return typedIn(nkb, texts, action, tab);
  }
  // The pack is remembered, so a step changes the settings as well.
  if (nkb.steps_pack(action)) {
    return JSON.parse(nkb.step_pack(inOrder(texts), action, today()));
  }
  // Walking the pack and starting it over need no page.
  return nkb.press_in_panel(inOrder(texts), action, today());
}

// Every change of what the extension keeps, one after another - a press, the
// page's later answer, what the panel says - so each reads what the one before
// kept and none writes over another.
let turn = Promise.resolve();

/** Runs `task` once every change before it is done, and gives its result. */
function inTurn(task) {
  const result = turn.then(task);
  turn = result.catch(() => {});
  return result;
}

// One press at a time: a shortcut pressed while the last press still runs is
// said and dropped, not queued (`W1`), as the program does.
let busy = false;

/**
 * Runs one press, `press(nkb, texts)` over the texts the extension keeps, and
 * keeps what it leaves - or says `action` came while the last press still
 * ran, once that press has kept what it left.
 */
async function run(action, press) {
  const nkb = await loadModule();
  if (busy || checkingForm) {
    await inTurn(async () => {
      const { session } = await kept();
      await keepSession(nkb.pressed_while_busy(session, action));
    });
    return;
  }
  busy = true;
  try {
    await inTurn(async () => {
      await keepLeft(await press(nkb, await kept()));
    });
  } finally {
    busy = false;
  }
}

// Where the last check of a form is kept, as the module writes it, and the tab
// it ran in, whose page alone holds what the fields held before.
const FORM = "form";
const FORM_TAB = "form-tab";

// Whether a check of a form runs, or waits for a press to end. A shortcut
// pressed meanwhile is said and dropped, as while a press runs.
let checkingForm = false;

async function formKept() {
  const session = await ext.storage.session.get(FORM);
  return session[FORM] ?? "";
}

async function keepForm(text) {
  await ext.storage.session.set({ [FORM]: text });
}

/** Asks the page of the tab `tabId` for `func`: its answer, `NO_ANSWER` where
 *  none came in time, or nothing where the page is gone. */
function formAsked(tabId, func, args = []) {
  return inTime(inTab(tabId, func, args), PAGE_WAIT_MS).catch(() => undefined);
}

/**
 * Starts a check in the page in front: the tab and what the page answered,
 * or the word of why there is none, and what it carries. Only a page where
 * the tester pressed a shortcut of the extension lets it in: the browser names
 * the address of no other.
 */
async function formStarted(packs, before, mode) {
  const front = await pressedIn(undefined);
  if (front?.id === undefined) {
    return { refused: "no-page" };
  }
  if (!front.url) {
    return { refused: "not-granted" };
  }
  try {
    if (await inTime(ensureLoaded(front.id), PAGE_WAIT_MS) === NO_ANSWER) {
      return { refused: "page-silent" };
    }
  } catch {
    return { refused: "no-access" };
  }
  const at = [pageOf(front.url), await browserNamed()];
  const started = await formAsked(front.id,
    (...given) => globalThis.nkbField.formStart(...given), [[packs, before], mode, at, today()]);
  if (typeof started?.form !== "string" && typeof started?.refused !== "string") {
    return { refused: "page-silent" };
  }
  return { ...started, tabId: front.id };
}

/** Ends the check in the page: what the fields hold by now. Runs in the page. */
const formEnded = () => globalThis.nkbField?.formEnd();

/**
 * One check of a form, field after field: the page is asked for one at a time,
 * and the whole check is kept after each, so the panel shows how far it is
 * and a page that hangs on a value stops it there. Half a second after the
 * last field, when a page has answered what it answers late, all are read once
 * more.
 */
async function formRun(mode) {
  const nkb = await loadModule();
  const [packs, before] = await Promise.all([packsKept(), formKept()]);
  const started = await formStarted(packs, before, mode);
  if (started.refused) {
    await keepForm(nkb.form_refused(before, started.refused, started.detail ?? ""));
    return;
  }
  let text = started.form;
  await ext.storage.session.set({ [FORM]: text, [FORM_TAB]: started.tabId });
  const stopped = async (answer) => {
    await keepForm(nkb.form_stopped(text, answer === NO_ANSWER ? "silent" : "left"));
  };
  for (let at = 0; at < started.count; at += 1) {
    const filled = await formAsked(started.tabId,
      (field) => globalThis.nkbField?.formFill(field), [at]);
    if (typeof filled !== "string") {
      await stopped(filled);
      // For when the page wakes up: it may send its form again. Nothing here
      // waits for that.
      inTab(started.tabId, formEnded).catch(() => {});
      return;
    }
    text = filled;
    await keepForm(text);
  }
  if (started.count > 0) {
    await new Promise((resolve) => {
      setTimeout(resolve, PAGE_ANSWER_MS);
    });
  }
  const last = await formAsked(started.tabId, formEnded);
  if (typeof last === "string") {
    await keepForm(last);
  } else {
    await stopped(last);
  }
}

/** Runs `task`, a check or a putting back, after the presses before it, and
 *  answers the panel once it is done. A second one asked for meanwhile is the
 *  second click of a double click: the panel's buttons are off while one
 *  runs. */
async function inForm(task) {
  if (!checkingForm) {
    checkingForm = true;
    try {
      await inTurn(task);
    } finally {
      checkingForm = false;
    }
  }
  return { done: true };
}

/** A check asked for in the panel: `again` with the values of the last one,
 *  any other word with the next ones. */
function formChecked({ form }) {
  return inForm(() => formRun(form));
}

/** Puts back what the fields of the last check held before it, in the tab it
 *  ran in. A page that is gone has nothing to put back, and that is said. */
function formBack() {
  return inForm(async () => {
    const nkb = await loadModule();
    const text = await formKept();
    const session = await ext.storage.session.get(FORM_TAB);
    const done = await formAsked(session[FORM_TAB], () => globalThis.nkbField?.formPutBack());
    await keepForm(done === NO_ANSWER ? nkb.form_refused(text, "back-silent", "")
      : nkb.form_put_back(text, done?.back ?? 0, done?.changed ?? 0, done?.gone ?? 0));
  });
}

// A check the browser ended the background under, kept as one that runs: said
// to have stopped, before anything else is done with it.
inTurn(async () => {
  const text = await formKept();
  if (text) {
    const nkb = await loadModule();
    const now = nkb.form_stopped(text, "closed");
    if (now !== text) {
      await keepForm(now);
    }
  }
}).catch((error) => console.error("Naughty Keyboard:", error));

// The name of the port an open side panel of Chrome holds to the background.
const PANEL_PORT = "panel";

// Chrome's side panels that are open, by the window each is in: the port each
// holds to the background (panel.js). A panel that closes takes its port with
// it, and so does a background that ends, after which each open panel holds
// a port to the next one.
const panels = new Map();

ext.runtime.onConnect.addListener((port) => {
  if (port.name !== PANEL_PORT || port.sender?.id !== ext.runtime.id || port.sender?.tab) {
    return;
  }
  port.onMessage.addListener((message) => {
    if (Number.isInteger(message?.window)) {
      panels.set(message.window, port);
    }
  });
  port.onDisconnect.addListener(() => {
    for (const [windowId, held] of panels) {
      if (held === port) {
        panels.delete(windowId);
      }
    }
  });
});

/**
 * Shows or hides the side panel. A browser opens one only from the tester's
 * own press, and only before the handler awaits anything, so whether the
 * panel is open is known here at once. Firefox's sidebar toggles. Chrome's
 * panel opens, and an open one is asked to close itself. Measured in Chrome
 * 158 on 2026-12-03: a panel's own `window.close()` closes it, and an open
 * after an `await` is refused.
 */
function togglePanel(tab) {
  if (ext.sidebarAction?.toggle) {
    ext.sidebarAction.toggle();
    return;
  }
  if (!ext.sidePanel?.open || tab?.windowId === undefined) {
    return;
  }
  const open = panels.get(tab.windowId);
  if (open) {
    open.postMessage({ close: true });
  } else {
    ext.sidePanel.open({ windowId: tab.windowId }).catch(() => {});
  }
}

// Where the background asks the panel to open "Find a value": the time of the
// press, kept in the session's storage until the panel says it took it - and,
// written with it, the text the window opens with.
const FIND = "find";
const OPENING = "find-opening";

/**
 * Opens the side panel, or answers why it did not: before any await, as
 * `togglePanel` does. One that is open already stays open, and the keyboard
 * stays in the page, so the window says to click it. Measured in Chrome 158
 * on 2026-12-08: an open of a panel that is open moves nothing, a close and
 * an open together leave it as it was, and an open after the close is
 * refused. Firefox 161 leaves the keyboard in the page at every opening.
 */
function openPanel(tab) {
  if (ext.sidebarAction?.open) {
    return ext.sidebarAction.open();
  }
  if (!ext.sidePanel?.open || tab?.windowId === undefined) {
    return Promise.reject(new Error("this browser has no side panel to open"));
  }
  return ext.sidePanel.open({ windowId: tab.windowId });
}

/**
 * The text "Find a value" opens with, from the field of the page the shortcut
 * was pressed in: the rule it declares, which the row of that rule's generator
 * offers (`find_opened_on` in crates/nkb-web). Empty where the page is
 * not one the extension may read - the browser's own pages, a grant gone -
 * and where it does not answer in time, so the window opens beside a page that
 * hangs.
 */
async function fieldOpening(tab) {
  try {
    const front = await pressedIn(tab);
    if (front?.id === undefined) {
      return "";
    }
    const text = await inTime(ensureLoaded(front.id)
      .then(() => inTab(front.id, () => globalThis.nkbField.findOpening(), [])), QUESTION_WAIT_MS);
    return typeof text === "string" ? text : "";
  } catch {
    return "";
  }
}

/**
 * The shortcut of "Find a value", pressed in a page: the side panel opens on
 * the window. The request waits in the session's storage, where a panel just
 * opening reads it as it starts and an open one hears it written. A panel the
 * browser did not open leaves no request behind to surprise the next opening.
 * The field is read after the panel is asked to open, which must come before
 * anything is awaited.
 */
function openFind(tab) {
  const opening = openPanel(tab);
  const asked = Date.now();
  fieldOpening(tab)
    .then((text) => ext.storage.session.set({ [FIND]: asked, [OPENING]: text }))
    .then(() => opening)
    .catch(async (error) => {
      const kept = await ext.storage.session.get(FIND);
      if (kept[FIND] === asked) {
        await ext.storage.session.remove(FIND);
      }
      console.error("Naughty Keyboard:", error);
    })
    .catch(() => {});
}

function onCommand(command, tab) {
  if (command === "toggle-visibility") {
    togglePanel(tab);
    return;
  }
  if (command === "open-packs") {
    openFind(tab);
    return;
  }
  run(command, (nkb, texts) => pressed(nkb, texts, command, tab))
    .catch((error) => console.error("Naughty Keyboard:", error));
}

/**
 * Keeps `after` as the copy of the tester's folder - an empty text forgets
 * it - with the session it leaves: one that starts over where the pack in
 * use, or the one the last value came from, reads otherwise now. In turn with
 * the presses, so none types from a copy half kept. Answers the browser's
 * words where it did not keep the copy - the storage is full - and then
 * nothing changed.
 */
function copyKept(after) {
  return inTurn(async () => {
    const nkb = await loadModule();
    const texts = await kept();
    const left = nkb.session_after_import(inOrder(texts), after, today());
    try {
      if (after) {
        await ext.storage.local.set({ [PACKS]: after });
      } else {
        await ext.storage.local.remove(PACKS);
      }
    } catch (error) {
      packsRead = null;
      return { failed: String(error?.message ?? error) };
    }
    packsRead = Promise.resolve(after);
    if (left !== texts.session) {
      await keepSession(left);
    }
    return {};
  });
}

/** Keeps the session `change(nkb, session)` gives, in turn with the presses. */
async function sessionChanged(change) {
  const nkb = await loadModule();
  await inTurn(async () => {
    const { session } = await kept();
    await keepSession(change(nkb, session));
  });
}

/** A press that walks the pack, as its shortcut does. The panel types nothing:
 *  its press of an action that types says so. */
function pressedInPanel({ press: action }) {
  return run(action, (nkb, texts) => nkb.press_in_panel(inOrder(texts), action, today()));
}

/** A choice in "Find a value". It runs as a press of the window's shortcut
 *  does: one that comes while a press still runs is said and dropped, so it
 *  never changes the pack under a value being typed. */
function chosenInPanel({ choose: { pack, value } }) {
  const wanted = typeof value === "string" ? value : "";
  return run("open-packs", (nkb, texts) =>
    JSON.parse(nkb.choose_value(inOrder(texts), pack, wanted, today())));
}

/** The generator window's values put in use. Nothing is remembered: the
 *  settings still name the pack, as the program's do (`D178`). */
function madeChosen({ made }) {
  return run("open-packs", (nkb, { session }) => nkb.choose_made(session, made, today()));
}

/** The panel opened "Find a value" on the request of the shortcut. */
async function findTaken({ found }) {
  const asked = await ext.storage.session.get(FIND);
  if (asked[FIND] === found) {
    await ext.storage.session.remove(FIND);
  }
}

/** The way each value meets the field, chosen in the panel. */
async function wayChosen({ way }) {
  const nkb = await loadModule();
  await inTurn(async () => {
    const { settings } = await kept();
    await ext.storage.local.set({ [SETTINGS]: nkb.settings_with_way(settings, way) });
  });
}

/** What the browser refused the panel: a Copy of a value or of the report
 *  block, with its words, or the page of a link at the panel's foot. */
function refusedInPanel({ failed, detail, link }) {
  const said = {
    copy: (nkb, session) => nkb.copy_failed(session, String(detail ?? "")),
    report: (nkb, session) => nkb.report_failed(session, String(detail ?? "")),
    page: (nkb, session) => nkb.page_failed(session, String(link ?? "")),
  };
  return sessionChanged(said[failed]);
}

/** A Copy button found its value gone from the packs. */
function valueGone() {
  return sessionChanged((nkb, session) => nkb.copy_gone(session));
}

// What the side panel asks for, one line for each: how its message is known,
// what is done, and whether the panel waits for an answer - it does for what
// the page says now, before the report block is copied, and for what came of a
// change of the folder's copy, and to know that a check of a form ended.
const REQUESTS = [
  { is: (asked) => asked.answer === true, answers: true,
    run: async () => ({ session: await answerKept(await answeringTab()) }) },
  { is: (asked) => typeof asked.import === "string", answers: true, run: (asked) => copyKept(asked.import) },
  { is: (asked) => asked.forget === true, answers: true, run: () => copyKept("") },
  { is: (asked) => typeof asked.press === "string", run: pressedInPanel },
  { is: (asked) => typeof asked.choose?.pack === "string", run: chosenInPanel },
  { is: (asked) => typeof asked.made === "string", run: madeChosen },
  { is: (asked) => Number.isFinite(asked.found), run: findTaken },
  { is: (asked) => typeof asked.way === "string", run: wayChosen },
  { is: (asked) => ["next", "again"].includes(asked.form), answers: true, run: formChecked },
  { is: (asked) => asked.form === "back", answers: true, run: formBack },
  { is: (asked) => ["copy", "report", "page"].includes(asked.failed), run: refusedInPanel },
  { is: (asked) => asked.gone === true, run: valueGone },
];

ext.commands.onCommand.addListener(onCommand);

// Only the extension's own pages send messages: it lets in no page and no
// other extension (no `externally_connectable`), and its script in a page
// sends none. A page of its own is known by its address, in the side panel
// and in a tab alike, and the script in a page has the page's address.
const OWN_PAGES = ext.runtime.getURL("");

ext.runtime.onMessage.addListener((message, sender, sendResponse) => {
  if (sender.id !== ext.runtime.id || !String(sender.url ?? "").startsWith(OWN_PAGES)) {
    return false;
  }
  const request = REQUESTS.find((each) => each.is(message ?? {}));
  if (!request) {
    return false;
  }
  const done = request.run(message).catch((error) => {
    console.error("Naughty Keyboard:", error);
    return undefined;
  });
  if (!request.answers) {
    return false;
  }
  done.then((reply) => sendResponse(reply ?? {}));
  return true;
});

/**
 * Gives other keys to the shortcuts a menu of the browser takes in its
 * language (`shortcuts_to_move` in crates/nkb-web): in Polish `Alt+Shift+N`
 * opens Firefox's Tools menu and never reaches the extension. Only Firefox
 * lets an extension set its own shortcuts. One that could not be set stays as
 * it was, and the panel says it opens a menu.
 */
async function moveShortcuts() {
  const [nkb, commands, { os }] = await Promise.all([
    loadModule(),
    ext.commands.getAll(),
    ext.runtime.getPlatformInfo(),
  ]);
  const moves = JSON.parse(nkb.shortcuts_to_move(commands.map((command) => command.name),
    commands.map((command) => command.shortcut ?? ""),
    [ext.runtime.getBrowserInfo ? "firefox" : "chromium", os, ext.i18n.getUILanguage()]));
  for (const move of moves) {
    await ext.commands.update(move);
  }
}

if (ext.commands.update) {
  ext.runtime.onInstalled.addListener(({ reason }) => {
    if (reason === "install" || reason === "update") {
      moveShortcuts().catch((error) => console.error("Naughty Keyboard:", error));
    }
  });
}

// The toolbar button opens the panel. Chrome does it itself when asked once,
// Firefox opens its sidebar from the button's click.
if (ext.sidePanel?.setPanelBehavior) {
  ext.sidePanel.setPanelBehavior({ openPanelOnActionClick: true }).catch(() => {});
} else if (ext.sidebarAction?.toggle) {
  ext.action.onClicked.addListener(() => ext.sidebarAction.toggle());
}
