// The side panel's controller: what the panel shows, handed to its view
// (panel-view.js), and what a click there does.
//
// What it shows is the module's model of what the extension keeps
// (`panel_model` in crates/nkb-web), with the browser's list of shortcuts
// beside it. It reads and never writes: a click that changes what the
// extension keeps goes to the background, the one place that writes it, and
// the panel draws again when the kept texts change. A Copy button copies here,
// in the click, which a clipboard asks for.

"use strict";

(() => {
  const ext = globalThis.browser ?? globalThis.chrome;
  const view = globalThis.nkbPanelView;
  const root = document.getElementById("panel");

  // The module's file, part of the extension.
  const MODULE_FILE = "nkb_web_bg.wasm";
  // A day of the calendar in milliseconds: the module counts days in UTC from
  // 1970-01-01, as the program does.
  const DAY_MS = 86400000;
  // How long a Copy button says it copied: the palette's two seconds.
  const COPIED_MS = 2000;
  // Where the background keeps the texts (background.js).
  const SETTINGS = "settings";
  const SESSION = "session";
  const PACKS = "packs";

  // What the panel holds for as long as it is open: what the tester folded or
  // opened, and the Copy button that copied a moment ago.
  const open = { keys: true, last: true, report: false };
  let copied = null;
  let copiedTimer = 0;
  // The drawing under way: a later one makes an earlier one stop short.
  let drawing = 0;
  // What the panel drew last - the kept texts, the browser's commands and the
  // model - so a key in "Find a value" is answered and drawn at once, without
  // a round to the storage, and its Copy buttons copy from the session it
  // drew. Null while the module did not load.
  let last = null;
  // The browser's word for its system, which the report block's line ends
  // follow (`report_to_copy` in crates/nkb-web). Known from the first drawing,
  // before any Copy button stands.
  let system = "";
  // "Find a value" while it is open: where it stands, as the text the module
  // wrote for it. Null while it is closed. The window starts afresh at every
  // opening, as the program's does.
  let finding = null;
  // The generator window while it is open, the same way: opened from the row
  // of a generator in "Find a value", which closes for it.
  let generating = null;
  // The pack folder window while it is open, opened from the head of "Find a
  // value", which stands under it again when it closes: what came of the
  // last click in it, as the module said it, or null.
  let folder = null;
  // Whether the About window is open, from its link at the panel's foot. The
  // module writes its words at every drawing.
  let aboutOpen = false;
  // Whether the Tools window is open, from its link at the panel's foot, and
  // the module's object that holds the texts of its boxes: made at the first
  // opening and kept until the panel closes, so the texts stay when the window
  // closes over them. They stand in its memory and nowhere else.
  let toolsOpen = false;
  let tools = null;
  // The window "Check the form" while it is open: the text of the last check,
  // as the background keeps it, what the window waits for or just did, in the
  // module's words (`form_model` in crates/nkb-web), and the click that asked
  // for a check last.
  let checking = null;
  // The copy of the tester's folder, read once while the panel is open: it
  // is the largest text the extension keeps, and it changes only at an
  // import, which the panel hears.
  let packs = null;

  let module = null;
  let nkb = null;

  /** The module, compiled once while the panel is open. */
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

  function text(key, ...substitutions) {
    return ext.i18n.getMessage(key, substitutions);
  }

  function today() {
    return Math.floor(Date.now() / DAY_MS);
  }

  /** The list of shortcuts: the browser's, with the ones that open a menu
   *  of the browser marked, and the module's sentence about them. */
  function keys(commands, taken) {
    return {
      fold: { label: text("panelShortcuts"), open: open.keys, does: "fold-keys",
        action: text("panelShortcutsAction") },
      rows: commands.filter((command) => command.description).map((command) => (
        command.shortcut
          ? { chord: command.shortcut, name: command.description,
            taken: taken?.actions.includes(command.name) ?? false }
          : { chord: text("panelNotSet"), name: command.description, unset: true })),
      change: { label: text("panelChangeShortcuts"), does: "change-shortcuts",
        action: text("panelChangeShortcutsAction") },
      warning: taken?.said,
    };
  }

  /** The settings, the copy of the folder and the session as the background
   *  keeps them. */
  async function kept() {
    const [local, session] = await Promise.all([
      ext.storage.local.get(packs === null ? [SETTINGS, PACKS] : SETTINGS),
      ext.storage.session.get(SESSION),
    ]);
    packs ??= local[PACKS] ?? "";
    return { settings: local[SETTINGS] ?? "", packs, session: session[SESSION] ?? "" };
  }

  /** What the panel holds open, in the module's words for it. */
  function state() {
    return [
      ...(open.last ? ["last"] : []),
      ...(open.report ? ["report"] : []),
      ...(copied ? [copied] : []),
    ];
  }

  /** The panel when its module did not load: its name and why. */
  function broken(error, commands) {
    return {
      title: text("extName"), opens: null, counter: "", next: null, last: null, choices: [],
      keys: keys(commands),
      said: [{ text: text("panelModuleFailed", String(error?.message ?? error)), tone: "risk" }],
    };
  }

  /**
   * Draws the panel from what it drew last, with "Find a value" or the
   * generator window over it while one is open - at once, for a key or a click
   * in the window.
   */
  function redraw() {
    if (!last) {
      return;
    }
    const find = finding === null ? null : JSON.parse(nkb.find_model(
      last.kept, finding, last.names, last.shortcuts, last.where, today()));
    const generator = generating === null ? null : JSON.parse(nkb.generator_model(generating));
    const shown = folder === null ? null
      : { ...JSON.parse(nkb.folder_model(last.packs)), news: folder.news };
    const about = aboutOpen ? JSON.parse(nkb.about_model()) : null;
    view.render(root, { ...last.model, find, generator, folder: shown, about,
      check: checkModel(), tools: toolsOpen ? toolsModel() : null }, on);
  }

  /** The window "Check the form", or nothing while it is closed. */
  function checkModel() {
    return checking === null ? null : JSON.parse(nkb.form_model(
      checking.text, last.names, last.shortcuts, last.where, checking.doing));
  }

  /** The Tools window, and the way to the rows of its list the view draws. */
  function toolsModel() {
    return { ...JSON.parse(tools.model()),
      rowsFrom: (first, many) => JSON.parse(tools.rows(first, many)) };
  }

  /** For the browser's console: a failure with no place of its own in the
   *  panel. */
  function unsaid(error) {
    console.error("Naughty Keyboard:", error);
  }

  /** Draws the panel again, from what the browser holds now. */
  function draw() {
    drawn().catch(unsaid);
  }

  /** The drawing: whatever stops it is said in the panel, which would
   *  otherwise stand as it stood before, or empty. */
  async function drawn() {
    const mine = ++drawing;
    let commands = [];
    try {
      const [listed, platform] = await Promise.all([
        ext.commands.getAll(),
        ext.runtime.getPlatformInfo(),
      ]);
      commands = listed;
      system = platform.os;
      nkb = await loadModule();
      const { settings, packs: copy, session } = await kept();
      const names = commands.map((command) => command.name);
      const shortcuts = commands.map((command) => command.shortcut ?? "");
      // The three texts as the module takes them, in one array.
      const texts = [settings, copy, session];
      // The browser: its kind, its system and the language of its own texts,
      // which decides the letters its menus open on.
      const where = [ext.runtime.getBrowserInfo ? "firefox" : "chromium", system,
        ext.i18n.getUILanguage()];
      const model = JSON.parse(
        nkb.panel_model(texts, names, shortcuts, where, state(), today()));
      model.keys = keys(commands, model.taken);
      if (mine === drawing) {
        last = { kept: texts, packs: copy, session, names, shortcuts, where, model };
        redraw();
      }
    } catch (error) {
      if (mine === drawing) {
        last = null;
        finding = null;
        generating = null;
        folder = null;
        aboutOpen = false;
        toolsOpen = false;
        checking = null;
        view.render(root, broken(error, commands), on);
      }
    }
  }

  /**
   * What a key or a click in "Find a value" came to, `text` as the module
   * gives it: where the window stands, or that it closed, and a choice for the
   * background to make. Answers whether the key was the window's.
   */
  function acted(text) {
    const done = JSON.parse(text);
    finding = done.close ? null : done.finding;
    if (done.choose) {
      ask({ choose: done.choose });
    }
    // The row of a generator: its window opens in place of this one.
    if (typeof done.generating === "string") {
      generating = done.generating;
    }
    // The row that adds the tester's own packs: the pack folder window opens
    // over this one, as its button in the head opens it.
    if (done.folder) {
      folder = { news: null };
    }
    redraw();
    return done.taken;
  }

  /**
   * What a key or a click in the generator window came to, as the module gives
   * it: where the window stands, or that it closed, and its values for the
   * background to put in use. Answers whether the key was the window's.
   */
  function generatorActed(text) {
    const done = JSON.parse(text);
    if (done.use) {
      ask({ made: done.generating });
    }
    generating = done.close ? null : done.generating;
    redraw();
    return done.taken;
  }

  /** What the panel's generator window hears: true when a key was its own. */
  function inGenerator(does, value) {
    if (generating === null || !last) {
      return false;
    }
    switch (does) {
      case "generator-key":
        return generatorActed(nkb.generator_key(
          generating, String(value?.key ?? ""), value?.modifiers ?? [], value?.choice));
      case "generator-click":
        generatorActed(nkb.generator_click(
          generating, String(value?.part ?? ""), value?.at ?? 0, value?.option ?? 0));
        return true;
      default:
        return false;
    }
  }

  /** What the panel's Tools window hears: true when a key was its own. */
  function inTools(does, value) {
    if (does === "tools-open" && last) {
      tools ??= new nkb.ToolsWindow(last.where[0], last.where[1]);
      toolsOpen = true;
      redraw();
      return true;
    }
    if (!toolsOpen) {
      return false;
    }
    let taken = true;
    if (does === "tools-key") {
      const done = JSON.parse(tools.key(String(value?.key ?? ""), value?.modifiers ?? []));
      taken = done.taken;
      toolsOpen = !done.close;
    } else if (does === "tools-click") {
      tools.click(String(value?.part ?? ""), value?.at ?? 0);
    } else if (does === "tools-close") {
      toolsOpen = false;
    }
    if (taken) {
      redraw();
    }
    return taken;
  }

  /**
   * A paste while the Tools window is open: its text, one UTF-16 code unit at
   * a time, for the box with the keyboard. The browser hands it over with the
   * tester's own paste, so the extension needs no permission to read the
   * clipboard and never does. The document hears it, not the box: Firefox says
   * a paste on the page's body where a script gave the box the focus.
   */
  function pasted(event) {
    if (!toolsOpen) {
      return;
    }
    event.preventDefault();
    const given = event.clipboardData?.getData("text/plain") ?? "";
    // What is past this would not fit a box and decides nothing.
    const units = new Uint16Array(Math.min(given.length, nkb.ToolsWindow.paste_reach()));
    for (let at = 0; at < units.length; at += 1) {
      units[at] = given.charCodeAt(at);
    }
    tools.paste(units);
    redraw();
  }

  /** What the panel's "Find a value" hears: true when a key was its own. */
  function inFind(does, value) {
    if (finding === null || !last) {
      return false;
    }
    switch (does) {
      case "find-key":
        return acted(nkb.find_key(last.kept, finding, String(value?.key ?? ""),
          value?.modifiers ?? [], today()));
      case "find-click":
        acted(nkb.find_click(last.kept, finding, value, today()));
        return true;
      case "find-toggle":
        finding = nkb.find_toggle(last.kept, finding, value, today());
        redraw();
        return true;
      case "find-close":
        finding = null;
        redraw();
        return true;
      default:
        return false;
    }
  }

  /** What the panel's pack folder window hears. */
  function inFolder(does) {
    switch (does) {
      case "folder-open":
        folder = { news: null };
        break;
      case "folder-close":
        folder = null;
        break;
      case "folder-import":
        pickFolder();
        return;
      case "folder-forget":
        changeCopy({ forget: true }, "forgotten", "not-forgotten", "").catch(unsaid);
        return;
      default:
        return;
    }
    redraw();
  }

  // Where the background keeps the last check of a form (background.js).
  const FORM = "form";

  /** What the window "Check the form" waits for or just did, drawn - unless it
   *  was closed since, or opened again. */
  function doing(shown, ...words) {
    if (shown === checking) {
      shown.doing = words;
      redraw();
    }
  }

  /** What the panel's window "Check the form" hears. */
  async function inForm(does) {
    if (does === "form-open") {
      const session = await ext.storage.session.get(FORM);
      checking = { text: session[FORM] ?? "", doing: [], asked: "form-next" };
      redraw();
      return;
    }
    const shown = checking;
    if (shown === null) {
      return;
    }
    switch (does) {
      case "form-close":
        checking = null;
        redraw();
        break;
      case "form-next":
      case "form-again":
      case "form-back": {
        const form = does.slice("form-".length);
        shown.asked = does;
        doing(shown, form === "back" ? "putting-back" : "starting");
        const reply = await ext.runtime.sendMessage({ form }).catch(() => undefined);
        doing(shown, ...(reply?.done ? [] : ["unanswered"]));
        break;
      }
      case "form-copy":
        await copyCheck(shown);
        break;
      default:
        break;
    }
  }

  /** Copies the whole check in the click that asked for it, and says for a
   *  moment that it did - or why it did not, until the next click. */
  async function copyCheck(shown) {
    try {
      await navigator.clipboard.writeText(nkb.form_ticket(shown.text, system) ?? "");
    } catch (error) {
      doing(shown, "not-copied", String(error?.message ?? error));
      return;
    }
    doing(shown, "copied");
    setTimeout(() => {
      if (shown.doing[0] === "copied") {
        doing(shown);
      }
    }, COPIED_MS);
  }

  /** What came of a click in the pack folder window, as the module said it. */
  function tell(news) {
    if (folder !== null) {
      folder = { news };
      redraw();
    }
  }

  /**
   * Hands a change of the copy to the background, which keeps it, and says
   * what came of it: `done` where the background kept it, else `failed`
   * with the browser's words.
   */
  async function changeCopy(message, done, failed, name) {
    const reply = await ext.runtime.sendMessage(message)
      .catch((error) => ({ failed: String(error?.message ?? error) }));
    const refused = typeof reply?.failed === "string";
    tell(JSON.parse(nkb.folder_news(refused ? failed : done, name, refused ? reply.failed : "")));
  }

  // The length the module reads as a file the browser would not read
  // (`import_copy` in crates/nkb-web).
  const UNREAD = 0xffffffff;

  /**
   * Imports the files of the folder the tester picked: the module says which
   * to read from their names and sizes, the panel reads those, the module
   * makes the copy of them, and the background keeps it. Nothing is read of
   * a file the module did not name, and nothing leaves the browser.
   */
  async function importFolder(files) {
    if (!files.length || !nkb) {
      return;
    }
    const paths = files.map((file) => file.webkitRelativePath || file.name);
    const sizes = files.map((file) => file.size);
    const plan = JSON.parse(nkb.import_plan(paths, sizes));
    if (plan.said !== undefined) {
      tell(plan);
      return;
    }
    const parts = [];
    const lengths = [];
    for (const at of plan.read) {
      try {
        const part = new Uint8Array(await files[at].arrayBuffer());
        parts.push(part);
        lengths.push(part.length);
      } catch {
        lengths.push(UNREAD);
      }
    }
    const bytes = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
    let offset = 0;
    for (const part of parts) {
      bytes.set(part, offset);
      offset += part.length;
    }
    const made = JSON.parse(nkb.import_copy(paths, sizes, bytes, lengths, today()));
    if (made.said !== undefined) {
      tell(made);
      return;
    }
    await changeCopy({ import: made.packs }, "imported", "not-kept", made.folder);
  }

  // The browser's picker of a folder: an element of the panel's own, never
  // drawn, which the window's Import button clicks - a picker opens only
  // from the tester's click.
  let picker = null;

  function pickFolder() {
    if (picker === null) {
      picker = document.createElement("input");
      picker.type = "file";
      picker.webkitdirectory = true;
      picker.hidden = true;
      picker.addEventListener("change", () => {
        const files = [...picker.files];
        // The same folder picked again is a change too.
        picker.value = "";
        importFolder(files).catch((error) => {
          tell(JSON.parse(nkb.folder_news("not-kept", "", String(error?.message ?? error))));
        });
      });
      document.body.append(picker);
    }
    picker.click();
  }

  // How long Copy of the report block waits for the background to ask the
  // page again what it says of the field. Past it the block is copied as drawn:
  // well inside the time a browser lets a click write the clipboard.
  const ANSWER_WAIT_MS = 1000;

  /**
   * Copies the report block with what the page says of the field now: the
   * background asks the page again first, and a page that checks a field when
   * the focus leaves it has answered once the tester clicked here.
   */
  async function copyReport(does) {
    const answer = await Promise.race([
      ext.runtime.sendMessage({ answer: true }).catch(() => undefined),
      new Promise((resolve) => {
        setTimeout(resolve, ANSWER_WAIT_MS);
      }),
    ]);
    const session = typeof answer?.session === "string" ? answer.session : last?.session ?? "";
    // No block means no value went out: the background's answer said so.
    copy(does, "report", () => nkb.report_to_copy(session, system));
  }

  /** Hands what the panel asks for to the background, which writes it. */
  function ask(message) {
    ext.runtime.sendMessage(message).catch(() => {});
  }

  /**
   * Copies the text `made` gives in the click that asked for it: the button
   * `does` names says so for a moment. What stops a copy is said by the
   * background, never swallowed: the browser's refusal, or a module that
   * failed - `kind` being what it was, a value or the report block - and
   * a value that is not in the packs any more.
   */
  function copy(does, kind, made) {
    let copiedText;
    try {
      copiedText = made();
    } catch (error) {
      ask({ failed: kind, detail: String(error?.message ?? error) });
      return;
    }
    if (copiedText === undefined) {
      if (kind === "copy") {
        ask({ gone: true });
      }
      return;
    }
    navigator.clipboard.writeText(copiedText).then(() => {
      copied = does;
      clearTimeout(copiedTimer);
      copiedTimer = setTimeout(() => {
        copied = null;
        draw();
      }, COPIED_MS);
      draw();
    }, (error) => ask({ failed: kind, detail: String(error?.message ?? error) }));
  }

  /**
   * The browser's own page of shortcuts. Firefox opens it on request, Chrome
   * as a tab: an extension may open that one page of Chrome's.
   */
  function openShortcutSettings() {
    if (ext.commands.openShortcutSettings) {
      ext.commands.openShortcutSettings();
    } else {
      ext.tabs.create({ url: "chrome://extensions/shortcuts" });
    }
  }

  /**
   * Opens the page of the link `link` names in a tab, on the tester's click:
   * the address is the module's (`page_of`), never one a script holds. A page
   * the browser did not open is said by the background, which names it.
   */
  function openPage(link) {
    const page = nkb?.page_of(String(link ?? ""));
    if (!page) {
      return;
    }
    ext.tabs.create({ url: page }).catch(() => ask({ failed: "page", link }));
  }

  function on(does, value) {
    if (String(does).startsWith("form-")) {
      inForm(does).catch(unsaid);
      return true;
    }
    if (String(does).startsWith("folder-")) {
      inFolder(does);
      return true;
    }
    if (String(does).startsWith("find-")) {
      return inFind(does, value);
    }
    if (String(does).startsWith("generator-")) {
      return inGenerator(does, value);
    }
    if (String(does).startsWith("tools-")) {
      return inTools(does, value);
    }
    switch (does) {
      case "open-packs":
        // The pack's name opens "Find a value", on the pack in use.
        finding = "";
        redraw();
        break;
      case "fold-keys":
        open.keys = !open.keys;
        draw();
        break;
      case "fold-last":
        open.last = !open.last;
        draw();
        break;
      case "fold-report":
        open.report = !open.report;
        draw();
        break;
      case "change-shortcuts":
        openShortcutSettings();
        break;
      case "open-page":
        openPage(value);
        break;
      case "about-open":
      case "about-close":
        aboutOpen = does === "about-open";
        redraw();
        break;
      case "copy-next":
        copy(does, "copy", () => nkb.value_text(last.packs, last.session, value, today()));
        break;
      case "copy-last":
        copy(does, "copy", () => nkb.last_value_text(last.packs, last.session));
        break;
      case "copy-report":
        copyReport(does).catch(unsaid);
        break;
      case "way":
        ask({ way: value });
        break;
      case "back-one-value":
      case "skip-value":
        // The arrows walk the pack as their shortcuts do.
        ask({ press: does });
        break;
      default:
        break;
    }
  }

  // The name of the port to the background (background.js).
  const PANEL_PORT = "panel";

  /**
   * Tells Chrome's background that this panel is open, and in which window,
   * so the shortcut that opened it closes it: the background asks, the panel
   * closes itself. A background that ends takes the port with it, and the
   * panel tells the next one. Firefox toggles its sidebar itself.
   */
  async function holdPort() {
    const { id } = await ext.windows.getCurrent();
    const port = ext.runtime.connect({ name: PANEL_PORT });
    port.onMessage.addListener((message) => {
      if (message?.close === true) {
        window.close();
      }
    });
    port.onDisconnect.addListener(() => {
      holdPort().catch(() => {});
    });
    port.postMessage({ window: id });
  }

  if (ext.sidePanel) {
    holdPort().catch(() => {});
  }

  // Where the background asks the panel to open "Find a value", and the text
  // the window opens with (background.js).
  const FIND = "find";
  const OPENING = "find-opening";

  /**
   * The shortcut of "Find a value" was pressed in a page: the window opens,
   * or stays where it stands when it is open, and the background hears that
   * the request was taken. `request` is the time of the press, or nothing, and
   * `opening` the text the window opens with: the rule of the field the
   * shortcut was pressed in, which an open window takes too. Every other
   * window gives way to it but one that asked for this very press.
   */
  function requested(request, opening) {
    if (!Number.isFinite(request)) {
      return;
    }
    ask({ found: request });
    // The press the window "Check the form" asked for: it let the extension
    // into the page, so the check it was for starts, with no window between.
    if (checkModel()?.asksPress) {
      inForm(checking.asked).catch(unsaid);
      return;
    }
    const fresh = typeof opening === "string" ? opening : "";
    finding = finding === null || !nkb ? fresh : nkb.find_reopened(finding, fresh);
    generating = null;
    folder = null;
    aboutOpen = false;
    toolsOpen = false;
    checking = null;
    redraw();
  }

  // What the background wrote, a shortcut set on the browser's page while the
  // panel is open (Firefox says so, Chrome does not, and the panel reads the
  // shortcuts again when it comes back into view).
  ext.storage.onChanged.addListener((changes, area) => {
    if (area === "session" && changes[FIND]) {
      requested(changes[FIND].newValue, changes[OPENING]?.newValue);
    }
    if (area === "session" && changes[FORM] && checking !== null) {
      checking.text = changes[FORM].newValue ?? "";
      checking.doing = [];
      redraw();
    }
    if (area === "local" && changes[PACKS]) {
      packs = changes[PACKS].newValue ?? "";
    }
    if ((area === "local" && (changes[SETTINGS] || changes[PACKS]))
      || (area === "session" && changes[SESSION])) {
      draw();
    }
  });
  // A panel the shortcut opened finds the request waiting.
  ext.storage.session.get([FIND, OPENING])
    .then((kept) => requested(kept[FIND], kept[OPENING]), () => {});
  ext.commands.onChanged?.addListener(draw);
  document.addEventListener("paste", pasted);
  // A shortcut with Space in it, pressed while a button of the panel holds the
  // keyboard, would press that button as well (Firefox 162, measured
  // 2026-12-25). The press itself is left alone, or Firefox would not run the
  // shortcut, and the button is pressed only as Space goes up - which may be
  // after the other keys did.
  let spaceInShortcut = false;
  document.addEventListener("keydown", (event) => {
    if (event.code === "Space") {
      spaceInShortcut = event.altKey || event.ctrlKey || event.metaKey;
    }
  }, true);
  document.addEventListener("keyup", (event) => {
    if (event.code === "Space" && spaceInShortcut) {
      event.preventDefault();
      spaceInShortcut = false;
    }
  }, true);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) {
      draw();
    }
  });
  draw();
})();
