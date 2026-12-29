//! What holds the keyboard focus in the window in front: a text field, surely
//! not a text field, or something this module cannot tell.
//!
//! # Why the question is asked at all
//!
//! The palette clears before it types - `Home`, `Shift+End`, `Delete` (`D54`) -
//! and that recipe keeps its promise "clearing never reaches beyond the field"
//! only while the focus IS in a field. With the focus on a list of files the
//! same three keys select from the first file to the last and delete them, on a
//! button a space from the value presses it, and on a web page with single-key
//! shortcuts every letter is a command (`OBS-135`). So the direct route asks
//! before pressing anything, the same way it asks about privileges (`D72`).
//!
//! # The measurement this stands on
//!
//! Probed 2026-09-24 on Windows 11 against applications with a KNOWN focus -
//! classic Win32 controls, Edge (Chromium), a Slint window, the console and a
//! File Explorer list - 24 readings, every one with the probed window in front:
//!
//! - the Win32 answers (`GetGUIThreadInfo`: the focus window and the caret) tell
//!   a field from a button only for classic controls. Chromium reports its one
//!   window and NO caret, in a text input and on a button alike - so the reading
//!   the documents planned (`OBS-42`: attach to the thread, ask `GetFocus`)
//!   cannot see the case testers meet most often,
//! - UI Automation tells them apart: `Edit` for inputs and text areas, `Group`
//!   with the Text pattern for `contenteditable`, `Button`, `Hyperlink`,
//!   `ListItem` (File Explorer too), `ComboBox` for a `select`, and a READ-ONLY
//!   `Document` for the page itself.
//!
//! The readings are the fixtures of the tests below, row for row.
//!
//! ⚠️ Corrected the same day: that probe also recorded Slint as `Pane` and this
//! text built on it. It was the probe's own doing - `Process.MainWindowHandle`
//! of a winit application is its hidden `Winit Thread Event Target`, the probe
//! brought THAT window to the front and the keyboard focus went with it. With
//! the real window in front, Slint answers `Edit` with both patterns from the
//! first request (measured twice, `tools/sonda-pole/zimne.ps1`).
//!
//! # A provider that is still waking up
//!
//! Measured 2026-09-24, four times out of four: a Chromium window nobody has
//! asked before answers the first requests with a placeholder - `Pane`, no
//! pattern, no native window - for 180-220 ms while it builds its tree, and
//! only then `Button` or `Edit`. Taken at its word, that `Pane` is `Unknown`
//! and the first press in a fresh browser typed into a button
//! (`tools/brak-pola.ps1`, three times out of three). So a `Pane` without a
//! native window is asked again, every [`LOOK_STEP_MS`], for at most
//! [`SECOND_LOOK_MS`], and the last answer is the one classified. Classic
//! controls come with a window, and Slint and a warm browser never answer
//! `Pane` for their fields, so nobody else waits. That `Pane` stays `Unknown`
//! for the same reason: a waking browser gives it for a text input too.
//!
//! The browser's own placeholder is asked longer. Measured 2026-12-16 with
//! Edge 159 on a slow virtual machine (`tools/sonda-pole/zimne.ps1 -Klient
//! produkt`): the placeholder is a `Pane` of the class `View`, the first request
//! alone took up to 1.5 s, and the real control came up to 1.8 s after it. Asked
//! for 500 ms, the first press in a fresh browser typed into a button on that
//! machine in every run of the full release check and in about one run in six
//! on its own. So a `Pane` of a class on
//! [`WAKING_BROWSER_CLASSES`] is asked for [`WAKING_BROWSER_LOOK_MS`], and any
//! other `Pane` without a window for [`SECOND_LOOK_MS`], as before - an
//! application whose focus really is such a pane waits no longer than it did.
//! Only these requests wake the browser: a client that asks through the .NET
//! UI Automation classes left the same Edge a placeholder for six seconds.
//! Chrome 158 on the same machine answers first with a `Pane` of the class
//! `Chrome_WidgetWin_1` and gives the real control about 0.1 s later, well
//! inside the short look. That class is not on the list on purpose: it is also
//! the class of every Electron application, such as Visual Studio Code.
//!
//! # A terminal is a field whose keys belong to someone else
//!
//! Measured 2026-09-24 (`OBS-141`), nothing pressed: a terminal answers the
//! same with a shell prompt waiting and with a full-screen program running in
//! it - Windows Terminal `Text` with the Text pattern, the VS Code terminal
//! (xterm.js) an `Edit` that takes typing. What `Home`, `Shift+End` and
//! `Delete` do there is decided by the program inside, which UI Automation does
//! not show: a prompt edits its line, a file manager may select to the last
//! file and delete. So a terminal is its own answer, [`FocusedInput::Terminal`]:
//! the value goes as before, the clearing recipe never. It is recognised by the
//! class name of the focused element, from a closed list of classes measured
//! as terminals ([`TERMINAL_CLASSES`]). The classic console gives its element
//! no class name, and its element comes from another process than its window
//! (`OBS-139`). Its row, `Document` with the Text pattern alone, is `Unknown`
//! whichever process answers, never a field - measured again 2026-11-18 under
//! the rule of a page another process draws (below): the clearing recipe
//! stays out of it.
//!
//! # A window that shows nothing inside it
//!
//! Measured 2026-10-11 (`OBS-175`, `tools/sondy/firefox-pola.ps1`): Firefox
//! with "Prevent accessibility services from accessing your browser" on in its
//! settings shows UI Automation its frame and nothing else - the focused
//! element is the window itself, a `Window` of the class `MozillaWindowClass`.
//! With the setting off, every field measured answered as a field. Nothing
//! there tells a field from the bookmarks library, so the clearing recipe stays
//! out as for any focus nobody recognised. But the cause is known and the
//! tester can change it, so it is its own answer,
//! [`FocusedInput::ClosedToAccessibility`], recognised by the type AND by a
//! closed list of measured classes ([`CLOSED_TO_ACCESSIBILITY_CLASSES`]) - the
//! sentence it brings names the setting (`D125`). It only narrows `Unknown`: a
//! `Window` had no other answer.
//!
//! # An editor that shows UI Automation only its window
//!
//! Measured 2026-11-28 (`tools/sonda-czyszczenie/sonda-czyszczenie.ps1`, scene
//! `notepadpp`, Notepad++ 8.9.9.1 on Windows Server 2025), as on 2026-09-24 on
//! Windows 11: the text of Notepad++ is a Scintilla control, and it answers
//! UI Automation as a `Pane` with no pattern - a native window of its own,
//! whose class is `Scintilla`. Nothing else in that reading tells it from any
//! other pane, so it was `Unknown` and the line was never cleared there. But
//! that class IS the control, the way `Edit` is the class of the classic edit
//! box: Scintilla is an editing component, and `Home`, `Shift+End` and
//! `Delete` act in it on the line the caret is on - the lines around it stay
//! (measured the same day, `tools/petla-aplikacji.ps1`, `notepadpp`). So a
//! `Pane` that is a window of its own, of a class on a closed list of measured
//! editors ([`EDITOR_CLASSES`]), is a [`FocusedInput::TextField`]. A read-only
//! Scintilla, a pane of results, takes the keys and keeps its text. `Home`
//! stops at the first character of text, so an indented line keeps its
//! indentation. Not here: LibreOffice, whose Writer and Calc both show the
//! frame alone (`OBS-177`) - and in Calc the recipe clears a whole row (`D76`).
//!
//! # A field that says it is read-only
//!
//! The probe of 2026-09-24 read a WinForms box with `ReadOnly` set and a web
//! input with `readonly` as an `Edit` whose Value pattern is read-only. Such a
//! field takes the focus and the keys and keeps its text. Until 2026-10-27 its
//! type alone made it a field, so the clearing recipe went to it as to any
//! field that takes typing. It is now
//! [`FocusedInput::Unknown`], as Linux answers an entry without the state
//! `EDITABLE` and macOS a text field whose value cannot be set (`D153`): the
//! value is sent, the clearing recipe never. Not
//! [`FocusedInput::NotTextField`], because sending a value into a read-only
//! field to see that it stays unchanged is a test of its own, and a refusal
//! would take that test away. The same holds for a `Group` or a `ComboBox`
//! with the Text pattern. A missing Value pattern says nothing about writing,
//! so it changes nothing.
//!
//! # A page another process draws into the window
//!
//! Measured 2026-11-18 (`OBS-264`, a WinForms window with WebView2 on Windows
//! Server 2025): in an application built on WebView2 the window in front
//! belongs to the host, and the page is drawn by `msedgewebview2.exe` into a
//! window of its own inside it. UI Automation hands over the focused element of
//! that process - `Edit` for an input, `Group` with the Text pattern for
//! `contenteditable`, as in Edge - and a rule that took only elements of the
//! process of the window in front read that focus as one left in another
//! application. So an element of another process is about the window in front
//! when the system says the keyboard focus is in a window of THAT process
//! inside the window in front: the window that holds the focus in the thread
//! of the window in front (`GetGUIThreadInfo`), whose top-level window
//! (`GetAncestor`, `GA_ROOT`) is the window in front. A focus left in another
//! application is in no window inside the window in front, so its element
//! still says nothing. The element is then classified as any other, and no
//! other element of UI Automation is read for it.
//!
//! # Six answers, and the unknown is never folded into another
//!
//! [`FocusedInput::NotTextField`] is claimed only for control types that take no
//! text by definition, and it is the only answer that stops a send. Everything
//! the module does not recognise, every read that fails, and every element of a
//! process that holds no focus in the window in front is
//! [`FocusedInput::Unknown`] - and `Unknown` presses exactly as before this
//! module existed. Guessing a cause the tool did not recognise is what
//! `product-spec.md` 9.3 forbids. A window closed to accessibility, and a read
//! that ran out of time ([`FocusedInput::Unanswered`]), press as `Unknown` does,
//! and are named apart only so the tester is told why.
//!
//! # What this reads, and what it does not
//!
//! Seven properties of ONE element, the one holding the focus: its process, its
//! control type, whether it has the Value pattern and whether that is
//! read-only, whether it has the Text pattern (asked of a `Group` and a
//! `ComboBox` only, the two types decided by it - see the cost below), whether
//! it is a window of its own (only compared with zero, for the second look
//! above), and its class
//! name - compared with [`TERMINAL_CLASSES`],
//! [`CLOSED_TO_ACCESSIBILITY_CLASSES`] and [`EDITOR_CLASSES`] where it is read
//! and dropped there, so
//! nothing past that comparison ever holds it. A class name is set
//! by whoever wrote the control, not by what the tester typed. Never its name,
//! never its value, never its text, never any other element. Of the system,
//! before it: the window that holds the keyboard focus in the thread of the
//! window in front, the top-level window that one lies in, and its process -
//! compared and dropped (the section above), never what any window shows.
//! `tests/field_reads_only_kinds.rs` holds the list and goes red when a
//! property is added to it - the promise "does not read the contents of
//! windows" (untouchable rule 17) rests on it.
//!
//! # Cost, and a hung application
//!
//! Measured through the managed client: 2-25 ms a read once the client exists,
//! ~100 ms for the first on a thread. The client is made once per thread and
//! kept. An application that does not answer would hold a UIA call for its
//! default timeouts - seconds - so both are set to [`TIMEOUT_MS`], and a
//! request that runs out of it (`UIA_E_TIMEOUT`) is
//! [`FocusedInput::Unanswered`], never a frozen palette. Only that code: a
//! request refused at once says nothing about time, and is `Unknown`.
//!
//! A question also costs the application asked. Chromium turns on its
//! accessibility for the pages of a browser when a client first asks about an
//! element of a page, and keeps it on until the browser closes - which modes,
//! it decides by what is asked (`ax_platform_node_win.cc`, Chromium 158). The
//! control type and the class name switch on the extended properties, and
//! nothing here can do without the type. A request for the Text pattern
//! switches on inline text boxes, the layout of every line of text on the
//! page, so that request is made only where the answer depends on it
//! (`asks_text_pattern`). Measured 2026-11-24 in Chrome 158 on Windows Server
//! 2025, one question about an `<input>`: `chrome://accessibility` lists text
//! metrics on when every element was asked for the pattern, and off since.

// On macOS the question is answered by accessibility (`macos/ax.rs`), on Linux by the
// bus of accessibility (`linux/atspi.rs`), and the machinery below is what Windows and
// the tests ask it with.
#![cfg_attr(
    any(target_os = "macos", target_os = "linux"),
    allow(
        dead_code,
        reason = "the UI Automation rules are not asked on macOS or on Linux"
    )
)]

use crate::WindowRef;
#[cfg(not(target_os = "macos"))]
use std::time::{Duration, Instant};

/// What holds the keyboard focus in a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusedInput {
    /// A control that takes typed text: an edit box, an editable document, a
    /// `contenteditable` region. Never one that says it is read-only.
    TextField,
    /// A terminal: it takes typed text, but what its keys do belongs to the
    /// program running in it, which UI Automation does not show. A value is
    /// sent there, the clearing recipe never (`OBS-141`).
    Terminal,
    /// A control that takes no text by definition - a button, a link, a list
    /// item, a page that is not editable. Keys sent there act on the control.
    NotTextField,
    /// Not recognised, not readable, not in the window in front, or a field
    /// that says it is read-only (`D153`). The send goes ahead exactly as
    /// before, without the clearing recipe.
    Unknown,
    /// A window that shows the system nothing inside it - Firefox while it
    /// keeps accessibility services out (`OBS-175`, `D125`). Pressed as
    /// `Unknown` is: the value is sent, the clearing recipe never.
    ClosedToAccessibility,
    /// The system did not identify the focus in time: the application did not
    /// answer within the limit of the question - one that has just opened a
    /// page or is busy (`OBS-258`). Pressed as `Unknown` is: the value is sent,
    /// the clearing recipe never. Named apart because the same press a moment
    /// later may find the application ready, which `Unknown` would not suggest.
    Unanswered,
}

/// How long one UI Automation request may take before the answer is `Unknown`.
///
/// ⚠️ An estimate, not a measurement of a hung application: ten times the
/// slowest read measured (25 ms), short enough that a tester does not feel a
/// press hang. Applies to making the connection and to each request separately.
pub const TIMEOUT_MS: u32 = 500;

/// How long a provider that may still be waking up is asked again.
///
/// ⚠️ Chosen from one measurement, not from a hung application: the waking
/// browser answered within 220 ms on this machine, and this is a bit more than
/// twice that. A heavier page or a slower machine may take longer, and then the
/// answer is `Unknown` and the send goes ahead as it did before the second
/// look existed.
pub const SECOND_LOOK_MS: u64 = 500;

/// How long the placeholder of a waking Chromium browser is asked again - a
/// `Pane` without a window, of a class on [`WAKING_BROWSER_CLASSES`].
///
/// ⚠️ Chosen from measurements on one slow machine, not from a hung browser:
/// the real control came up to 1.8 s after the first request there, and this is
/// a bit more than half again as long. The cost is paid by the first press in a
/// browser nobody has asked before, and by every press into a browser whose
/// placeholder never gives way (no such browser was seen in the measurements),
/// which then waits this long and sends as it did before the second look
/// existed.
pub const WAKING_BROWSER_LOOK_MS: u64 = 3000;

// The longer look is the point of the placeholder's class: never the shorter.
const _: () = assert!(WAKING_BROWSER_LOOK_MS > SECOND_LOOK_MS);

/// The pause between two looks - the probe asked every 40 ms and saw the
/// answer change between the third and the fourth request.
pub const LOOK_STEP_MS: u64 = 40;

/// What holds the keyboard focus in `window`, asked fresh.
///
/// Returns [`FocusedInput::Unknown`] on systems without UI Automation.
#[must_use]
pub fn focused_input(window: WindowRef) -> FocusedInput {
    #[cfg(target_os = "macos")]
    {
        crate::macos::focused_input(window)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = window;
        crate::linux::focused_input()
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        focused_input_by_facts(window)
    }
}

/// Waits, once a window of this program gave the keyboard back, until the system says what
/// has it now - for at most [`SECOND_LOOK_MS`], and then the press goes on as it is.
///
/// On Linux the answer comes from the bus of accessibility, which every application tells
/// of its own focus. Measured 2026-12-29 on GNOME: the first look after our window was
/// hidden still found the focus in it, the next one 0.2 s later in the field under test. A
/// value typed on the first answer was added to what the field held, because an unknown
/// control is not cleared.
///
/// Elsewhere there is nothing to wait for: the hand-back itself reads the system until the
/// field's window is in front.
pub fn await_focus() {
    #[cfg(target_os = "linux")]
    crate::linux::await_focus();
}

/// The question asked through the facts of one element, as Windows reads them.
#[cfg(not(target_os = "macos"))]
fn focused_input_by_facts(window: WindowRef) -> FocusedInput {
    let read = platform::facts(window).and_then(|first| {
        let start = Instant::now();
        let again = || {
            std::thread::sleep(Duration::from_millis(LOOK_STEP_MS));
            platform::facts(window)
        };
        settle(first, again, || {
            u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX)
        })
    });
    answer(read)
}

/// Why UI Automation gave no facts about the focused element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
enum Unread {
    /// A request ran out of [`TIMEOUT_MS`]: the application did not answer in
    /// time.
    Late,
    /// Anything else - no client, a request refused at once, an element of a
    /// process that holds no focus in the window in front, a property that came
    /// back in another kind.
    Other,
}

/// `UIA_E_TIMEOUT`, what a request answers when it ran out of its limit.
/// Fixed by the platform (`UIAutomationCoreApi.h`), repeated here so the rule
/// is tested on every system - a Windows-only test pins it to `windows-sys`.
const UIA_E_TIMEOUT: u32 = 0x8013_1505;

/// Why a request that failed with `code` gave nothing: only the code of a
/// request that ran out of time is about time.
#[cfg_attr(not(windows), allow(dead_code))]
const fn unread_of(code: u32) -> Unread {
    if code == UIA_E_TIMEOUT {
        Unread::Late
    } else {
        Unread::Other
    }
}

/// The answer to a reading: what its facts make of the focus, or why there
/// are none.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn answer(read: Result<Facts, Unread>) -> FocusedInput {
    match read {
        Ok(facts) => classify(&facts),
        Err(Unread::Late) => FocusedInput::Unanswered,
        Err(Unread::Other) => FocusedInput::Unknown,
    }
}

/// What UI Automation said about the focused element - all of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Facts {
    control_type: i32,
    /// `Some(read_only)` when the element has the Value pattern.
    value: Option<bool>,
    /// Whether the element has the Text pattern.
    text: bool,
    /// Whether the element is a native window of its own. Chromium's elements
    /// and Slint's are not, classic controls are.
    windowed: bool,
    /// Which closed list the element's class name is on, if any. The name
    /// itself is not kept.
    class: KnownClass,
}

/// The processes whose element is about the window in front - see the module
/// text, "A page another process draws into the window".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
struct Owners {
    /// The process of the window in front.
    window: u32,
    /// The process of the window that holds the keyboard focus in the thread of
    /// the window in front, when the system names one and it lies inside the
    /// window in front.
    focus: Option<u32>,
}

impl Owners {
    /// Whether an element of `process` is about the window in front.
    #[cfg_attr(not(windows), allow(dead_code))]
    fn include(self, process: u32) -> bool {
        process == self.window || self.focus == Some(process)
    }
}

/// Class names of the focused element that mean a terminal, each measured
/// (`tools/sonda-czyszczenie/sonda-czyszczenie.ps1`, scenes `terminal` and
/// `vscode`, 2026-09-24).
///
/// - `TermControl` - Windows Terminal, a `Text` element with the Text pattern,
/// - `xterm-helper-textarea` - the hidden text area through which xterm.js
///   takes typing: the VS Code terminal, and by the way xterm.js is built
///   every terminal made with it (not measured beyond VS Code).
///
/// Compared whole and with case, so a class that merely contains one of these
/// is not a terminal. A class missing here makes a terminal answer as it did
/// before this list - the only cost of a gap is a recipe pressed where it
/// should not be, which is why a new entry needs a measurement, not a guess.
pub const TERMINAL_CLASSES: &[&str] = &["TermControl", "xterm-helper-textarea"];

/// Class names of a focused `Window` that shows the system nothing inside it,
/// each measured (`tools/sondy/firefox-pola.ps1 -BezDostepnosci`, 2026-10-11,
/// `OBS-175`).
///
/// - `MozillaWindowClass` - Firefox with "Prevent accessibility services from
///   accessing your browser" on (`accessibility.force_disabled = 1`). Every
///   application built on its engine names its windows so, and none of them
///   was measured beyond Firefox.
///
/// 🔴 Deliberately NOT here: `SALFRAME`, the frame of LibreOffice, which gives
/// the same frame-only answer before UI Automation first asks inside it
/// (`OBS-177`). Its cause is not a setting the tester can change, and the
/// sentence of this answer names one. Compared whole and with case, as
/// [`TERMINAL_CLASSES`] is, and a new entry needs a measurement too.
pub const CLOSED_TO_ACCESSIBILITY_CLASSES: &[&str] = &["MozillaWindowClass"];

/// Class names of a focused `Pane` that is an editing control, each measured
/// (module text, "An editor that shows UI Automation only its window").
///
/// - `Scintilla` - the editing component of Notepad++ (8.9.9.1, 2026-11-28),
///   which every application built on it names so unless it registers a class
///   of its own. None was measured beyond Notepad++.
///
/// Compared whole and with case, as [`TERMINAL_CLASSES`] is. 🔴 This list is
/// the one that lets the clearing recipe in, so a class missing here costs a
/// line not cleared, and a class wrongly here a recipe pressed into something
/// that is not an editor - a new entry needs a measurement of what the recipe
/// does there, not only of what UI Automation answers.
pub const EDITOR_CLASSES: &[&str] = &["Scintilla"];

/// Class names of the placeholder a Chromium browser answers with while it
/// builds its tree, each measured (module text, "A provider that is still
/// waking up").
///
/// - `View` - the generic element of the browser's own interface, which held
///   the focus of a fresh Edge 159 until its page came up (2026-12-16).
///
/// Compared whole and with case, as [`TERMINAL_CLASSES`] is. A class wrongly
/// here costs only time - a pane of it is asked for [`WAKING_BROWSER_LOOK_MS`]
/// and then sent to as `Unknown`, as before - and a class missing here a first
/// press that may type into a button on a slow machine.
pub const WAKING_BROWSER_CLASSES: &[&str] = &["View"];

/// Which closed list a class name is on - each list is a different answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
enum KnownClass {
    /// On no list: the element is decided by its type and patterns.
    Other,
    /// One of [`TERMINAL_CLASSES`].
    Terminal,
    /// One of [`CLOSED_TO_ACCESSIBILITY_CLASSES`].
    ClosedToAccessibility,
    /// One of [`EDITOR_CLASSES`].
    Editor,
    /// One of [`WAKING_BROWSER_CLASSES`].
    WakingBrowser,
}

/// Which closed list a class name, as the UTF-16 units UI Automation hands
/// over, is on. Compared unit by unit, so the name is never turned into a
/// string that could outlive the comparison. Called by the Windows reading
/// only - elsewhere there is no focus to ask about - and by the tests.
#[cfg_attr(not(windows), allow(dead_code))]
fn known_class(units: &[u16]) -> KnownClass {
    if on_list(TERMINAL_CLASSES, units) {
        KnownClass::Terminal
    } else if on_list(CLOSED_TO_ACCESSIBILITY_CLASSES, units) {
        KnownClass::ClosedToAccessibility
    } else if on_list(EDITOR_CLASSES, units) {
        KnownClass::Editor
    } else if on_list(WAKING_BROWSER_CLASSES, units) {
        KnownClass::WakingBrowser
    } else {
        KnownClass::Other
    }
}

/// Whether `units` spell one of the names on `list`, whole and with case.
#[cfg_attr(not(windows), allow(dead_code))]
fn on_list(list: &[&str], units: &[u16]) -> bool {
    list.iter()
        .any(|name| name.encode_utf16().eq(units.iter().copied()))
}

/// Whether an answer looks like a provider that has not built its tree yet:
/// a `Pane` that is not a window of its own. See the module text.
fn worth_a_second_look(facts: &Facts) -> bool {
    facts.control_type == control::PANE && !facts.windowed
}

/// How long, counted from the first answer, an answer is worth asking again:
/// none for an answer that is not a waking provider, longer for the browser's
/// own placeholder than for any other pane. See the module text.
fn look_budget_ms(facts: &Facts) -> Option<u64> {
    if !worth_a_second_look(facts) {
        None
    } else if facts.class == KnownClass::WakingBrowser {
        Some(WAKING_BROWSER_LOOK_MS)
    } else {
        Some(SECOND_LOOK_MS)
    }
}

/// The answer to classify: `first`, or - while it looks like a waking
/// provider and `elapsed_ms` since the first answer is inside its budget -
/// whatever `again` reads next. The budget is that of the latest answer. A read
/// that fails on the way fails the whole, the same as a first read that fails:
/// the focus may have left the window, and then nothing is known about it.
fn settle<E>(
    first: Facts,
    mut again: impl FnMut() -> Result<Facts, E>,
    mut elapsed_ms: impl FnMut() -> u64,
) -> Result<Facts, E> {
    let mut facts = first;
    while let Some(budget) = look_budget_ms(&facts) {
        if elapsed_ms() >= budget {
            break;
        }
        facts = again()?;
    }
    Ok(facts)
}

/// UI Automation control type identifiers.
///
/// Fixed by the platform (`UIAutomationClient.h`), repeated here so the rule
/// compiles and is tested on every system. A Windows-only test pins each one to
/// the `windows-sys` constant of the same name, so they cannot drift.
mod control {
    pub const BUTTON: i32 = 50000;
    pub const CHECK_BOX: i32 = 50002;
    pub const COMBO_BOX: i32 = 50003;
    pub const EDIT: i32 = 50004;
    pub const HYPERLINK: i32 = 50005;
    pub const IMAGE: i32 = 50006;
    pub const LIST_ITEM: i32 = 50007;
    pub const LIST: i32 = 50008;
    pub const MENU: i32 = 50009;
    pub const MENU_BAR: i32 = 50010;
    pub const MENU_ITEM: i32 = 50011;
    pub const PROGRESS_BAR: i32 = 50012;
    pub const RADIO_BUTTON: i32 = 50013;
    pub const SCROLL_BAR: i32 = 50014;
    pub const SLIDER: i32 = 50015;
    pub const STATUS_BAR: i32 = 50017;
    pub const TAB: i32 = 50018;
    pub const TAB_ITEM: i32 = 50019;
    pub const TOOL_BAR: i32 = 50021;
    pub const TOOL_TIP: i32 = 50022;
    pub const TREE: i32 = 50023;
    pub const TREE_ITEM: i32 = 50024;
    pub const GROUP: i32 = 50026;
    // Named for the tests: Windows Terminal answers with it, and the rule
    // decides a terminal by its class, never by this type - static text
    // answers `Text` too.
    #[cfg_attr(not(test), allow(dead_code))]
    pub const TEXT: i32 = 50020;
    pub const THUMB: i32 = 50027;
    pub const DOCUMENT: i32 = 50030;
    pub const SPLIT_BUTTON: i32 = 50031;
    // A window itself holds the focus where the application shows nothing
    // inside it (`D125`), and the rule decides that by the class as well -
    // every top-level window is a `Window`.
    pub const WINDOW: i32 = 50032;
    // A `Pane` stays `Unknown` - a waking browser gives it for a text input too
    // - unless it is a window of its own of an editor class (module text).
    pub const PANE: i32 = 50033;
    pub const HEADER: i32 = 50034;
    pub const HEADER_ITEM: i32 = 50035;
    pub const TITLE_BAR: i32 = 50037;
    pub const SEPARATOR: i32 = 50038;
}

/// Control types that take no text by definition, whatever else they carry.
///
/// Measured in the probe: `BUTTON`, `CHECK_BOX`, `HYPERLINK`, `LIST_ITEM`,
/// `SLIDER`. The rest by what the type is: a list or tree itself (the same
/// clearing hazard as its items - `Home`, `Shift+End` select them all), menus
/// (letters are mnemonics), tabs, headers (space sorts), and controls that show
/// rather than take (an image, a progress bar, a status bar, a tooltip).
///
/// 🔴 Deliberately NOT here: `Pane` (a waking browser, text inputs too), `Custom`, `Window`, `Text`
/// (terminals may report it), `Spinner` and `Calendar` (they take digits and
/// dates), and the grid family - `DataGrid`, `DataItem`, `Table` - because a
/// spreadsheet takes typing in its cells and none of it was measured.
const NOT_TEXT: &[i32] = &[
    control::BUTTON,
    control::CHECK_BOX,
    control::HYPERLINK,
    control::IMAGE,
    control::LIST_ITEM,
    control::LIST,
    control::MENU,
    control::MENU_BAR,
    control::MENU_ITEM,
    control::PROGRESS_BAR,
    control::RADIO_BUTTON,
    control::SCROLL_BAR,
    control::SLIDER,
    control::STATUS_BAR,
    control::TAB,
    control::TAB_ITEM,
    control::TOOL_BAR,
    control::TOOL_TIP,
    control::TREE,
    control::TREE_ITEM,
    control::THUMB,
    control::SPLIT_BUTTON,
    control::HEADER,
    control::HEADER_ITEM,
    control::TITLE_BAR,
    control::SEPARATOR,
];

/// The decision, apart from the reading, so it can be checked on every system.
fn classify(facts: &Facts) -> FocusedInput {
    // Before the type: the VS Code terminal is an `Edit`, and an `Edit` is a
    // field everywhere else.
    if facts.class == KnownClass::Terminal {
        return FocusedInput::Terminal;
    }
    // The window itself holding the focus, of a class measured to show nothing
    // inside it (`D125`). The type alone says nothing - every top-level window
    // is a `Window` - and the class alone could be any element's, so both.
    if facts.class == KnownClass::ClosedToAccessibility && facts.control_type == control::WINDOW {
        return FocusedInput::ClosedToAccessibility;
    }
    // An editing control that UI Automation shows as a bare pane (module text).
    // The class, the type and a window of its own, all three: a web page can
    // name its own elements anything, and those are not windows.
    if facts.class == KnownClass::Editor && facts.control_type == control::PANE && facts.windowed {
        return FocusedInput::TextField;
    }
    match facts.control_type {
        control::EDIT => field_unless_read_only(facts.value),
        // A rich edit box is a writable `Document`. A web page that is not
        // editable is a READ-ONLY `Document`, and there a letter can be a
        // command of the application under test. A `Document` with the Text
        // pattern and no Value pattern is how the classic console answers - and
        // the console answers so under a full-screen program as well (`OBS-141`),
        // so it is not claimed as a field. Its element comes from another
        // process than its window, so today it never gets this far (`OBS-139`),
        // and this arm keeps that from turning into clearing if it ever does.
        // Decided by the Value pattern alone, so the Text pattern is not asked.
        control::DOCUMENT => match facts.value {
            Some(true) => FocusedInput::NotTextField,
            Some(false) => FocusedInput::TextField,
            None => FocusedInput::Unknown,
        },
        // `contenteditable` in Chromium. A group without text is a container
        // of something else, and the module does not know of what.
        control::GROUP if facts.text => field_unless_read_only(facts.value),
        // An editable combo box passes the focus to its edit box, so a focused
        // combo box without text is a closed list - a `select` in a browser.
        control::COMBO_BOX if facts.text => field_unless_read_only(facts.value),
        control::COMBO_BOX => FocusedInput::NotTextField,
        other if NOT_TEXT.contains(&other) => FocusedInput::NotTextField,
        _ => FocusedInput::Unknown,
    }
}

/// Whether [`classify`] reads the Text pattern for this control type - the
/// two types where it tells a field from a container or a closed list.
///
/// Every other type is decided without it, so it is not asked there: in
/// Chromium a request for the Text pattern of a page element switches on the
/// browser's inline text boxes for the whole page (`AXMode::kInlineTextBoxes`,
/// `ax_platform_node_win.cc` in Chromium 158), and the browser keeps that mode
/// until it closes. An `<input>` or a `<textarea>` is an `Edit`, so the field
/// testers meet most often no longer asks it. A test holds this list to the
/// arms of the decision.
#[cfg_attr(not(windows), allow(dead_code))]
const fn asks_text_pattern(control_type: i32) -> bool {
    matches!(control_type, control::GROUP | control::COMBO_BOX)
}

/// A control whose type and patterns take text: a field, unless its Value
/// pattern says it is read-only (`D153`, module text). A read-only `Document`
/// is not decided here - that is a page, where a letter can be a command.
const fn field_unless_read_only(value: Option<bool>) -> FocusedInput {
    match value {
        Some(true) => FocusedInput::Unknown,
        Some(false) | None => FocusedInput::TextField,
    }
}

#[cfg(windows)]
mod platform {
    use super::{
        Facts, KnownClass, Owners, TIMEOUT_MS, Unread, asks_text_pattern, known_class, unread_of,
    };
    use crate::WindowRef;
    use core::ffi::c_void;
    use core::ptr::{null, null_mut};
    use std::cell::RefCell;
    use windows_sys::Win32::Foundation::{HWND, RPC_E_CHANGED_MODE, SysStringLen};
    use windows_sys::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize,
    };
    use windows_sys::Win32::System::Variant::{VARIANT, VT_BOOL, VT_BSTR, VT_I4, VariantClear};
    use windows_sys::Win32::UI::Accessibility::CUIAutomation8;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GA_ROOT, GUITHREADINFO, GetAncestor, GetGUIThreadInfo, GetWindowThreadProcessId,
    };
    use windows_sys::core::{GUID, HRESULT};

    /// `IUIAutomation2`, which adds the two timeouts to `IUIAutomation`.
    const IID_IUIAUTOMATION2: GUID = GUID::from_u128(0x34723aff_0c9d_49d0_9896_7ab52df8cd8a);

    // The seven properties read, and the only ones - see the module text and
    // `tests/field_reads_only_kinds.rs`, which holds this list.
    pub(super) const PROPERTY_PROCESS_ID: i32 = 30002;
    pub(super) const PROPERTY_CONTROL_TYPE: i32 = 30003;
    pub(super) const PROPERTY_CLASS_NAME: i32 = 30012;
    pub(super) const PROPERTY_NATIVE_WINDOW_HANDLE: i32 = 30020;
    pub(super) const PROPERTY_IS_TEXT_PATTERN_AVAILABLE: i32 = 30040;
    pub(super) const PROPERTY_IS_VALUE_PATTERN_AVAILABLE: i32 = 30043;
    pub(super) const PROPERTY_VALUE_IS_READ_ONLY: i32 = 30046;

    // Positions in the COM method tables, counted from the start of each
    // table: `IUnknown` takes 0-2. Taken from the `windows` crate 0.62.2
    // (`IUIAutomation_Vtbl`, `IUIAutomation2_Vtbl`, `IUIAutomationElement_Vtbl`)
    // rather than counted from memory, 2026-09-24.
    const SLOT_RELEASE: usize = 2;
    const SLOT_GET_FOCUSED_ELEMENT: usize = 8;
    const SLOT_GET_CURRENT_PROPERTY_VALUE: usize = 10;
    const SLOT_SET_CONNECTION_TIMEOUT: usize = 61;
    const SLOT_SET_TRANSACTION_TIMEOUT: usize = 63;

    type Raw = *mut c_void;

    /// The function at `slot` of `object`'s method table.
    ///
    /// # Safety
    ///
    /// `object` must be a live COM interface pointer whose table has `slot`,
    /// and `F` must be that method's exact signature.
    unsafe fn method<F: Copy>(object: Raw, slot: usize) -> F {
        let table = unsafe { *object.cast::<*const *const c_void>() };
        let entry = unsafe { *table.add(slot) };
        unsafe { core::mem::transmute_copy::<*const c_void, F>(&entry) }
    }

    /// A COM reference this module holds, released on every path out.
    struct Com(Raw);

    impl Drop for Com {
        fn drop(&mut self) {
            let release: unsafe extern "system" fn(Raw) -> u32 =
                unsafe { method(self.0, SLOT_RELEASE) };
            unsafe { release(self.0) };
        }
    }

    /// One `CoInitializeEx` this thread owns, undone when the client goes.
    struct Apartment {
        owned: bool,
    }

    impl Drop for Apartment {
        fn drop(&mut self) {
            if self.owned {
                unsafe { CoUninitialize() };
            }
        }
    }

    /// The UI Automation client of this thread. Field order is drop order:
    /// the reference goes before the apartment it lives in.
    struct Client {
        automation: Com,
        _apartment: Apartment,
    }

    thread_local! {
        static CLIENT: RefCell<Option<Client>> = const { RefCell::new(None) };
    }

    impl Client {
        fn new() -> Option<Self> {
            let joined = unsafe { CoInitializeEx(null(), COINIT_MULTITHREADED as u32) };
            // S_OK and S_FALSE both count and both must be undone. A thread that
            // chose a single-threaded apartment before us answers
            // RPC_E_CHANGED_MODE: UI Automation works there too, and there is
            // nothing of ours to undo.
            let apartment = Apartment { owned: joined >= 0 };
            if joined < 0 && joined != RPC_E_CHANGED_MODE {
                return None;
            }
            let mut raw: Raw = null_mut();
            let made: HRESULT = unsafe {
                CoCreateInstance(
                    &CUIAutomation8,
                    null_mut(),
                    CLSCTX_INPROC_SERVER,
                    &IID_IUIAUTOMATION2,
                    &mut raw,
                )
            };
            if made < 0 || raw.is_null() {
                return None;
            }
            let automation = Com(raw);
            // Without both timeouts a hung application would hold the press for
            // seconds, so a client that cannot set them is not used at all.
            let set_connection: unsafe extern "system" fn(Raw, u32) -> HRESULT =
                unsafe { method(raw, SLOT_SET_CONNECTION_TIMEOUT) };
            let set_transaction: unsafe extern "system" fn(Raw, u32) -> HRESULT =
                unsafe { method(raw, SLOT_SET_TRANSACTION_TIMEOUT) };
            if unsafe { set_connection(raw, TIMEOUT_MS) } < 0
                || unsafe { set_transaction(raw, TIMEOUT_MS) } < 0
            {
                return None;
            }
            Some(Self {
                automation,
                _apartment: apartment,
            })
        }

        fn facts(&self, owners: Owners) -> Result<Facts, Unread> {
            let get_focused: unsafe extern "system" fn(Raw, *mut Raw) -> HRESULT =
                unsafe { method(self.automation.0, SLOT_GET_FOCUSED_ELEMENT) };
            let mut raw: Raw = null_mut();
            let asked = unsafe { get_focused(self.automation.0, &mut raw) };
            if asked < 0 {
                return Err(unread(asked));
            }
            if raw.is_null() {
                return Err(Unread::Other);
            }
            let element = Com(raw);
            // The focus of the SYSTEM, which is not always inside the window in
            // front - a race, a focus left in another application. An element
            // of a process the window in front does not hold the focus for says
            // nothing about this window.
            let owner = u32::try_from(int_property(&element, PROPERTY_PROCESS_ID)?)
                .map_err(|_| Unread::Other)?;
            if !owners.include(owner) {
                return Err(Unread::Other);
            }
            let control_type = int_property(&element, PROPERTY_CONTROL_TYPE)?;
            let value = if bool_property(&element, PROPERTY_IS_VALUE_PATTERN_AVAILABLE)? {
                Some(bool_property(&element, PROPERTY_VALUE_IS_READ_ONLY)?)
            } else {
                None
            };
            // Asked only where the decision reads it: see `asks_text_pattern`.
            let text = if asks_text_pattern(control_type) {
                bool_property(&element, PROPERTY_IS_TEXT_PATTERN_AVAILABLE)?
            } else {
                false
            };
            // Compared with zero and dropped - the handle itself is not kept.
            let windowed = int_property(&element, PROPERTY_NATIVE_WINDOW_HANDLE)? != 0;
            let class = class_of(&element);
            Ok(Facts {
                control_type,
                value,
                text,
                windowed,
                class,
            })
        }
    }

    /// Why a request that answered `code` gave nothing - the HRESULT compared
    /// with the platform's error codes bit for bit.
    const fn unread(code: HRESULT) -> Unread {
        unread_of(code.cast_unsigned())
    }

    /// Which closed list the element's class name is on. Read, compared and
    /// released here - the name goes nowhere else. A class that cannot be read
    /// is on no list: the element is then decided by its type, as it was before
    /// classes were asked.
    fn class_of(element: &Com) -> KnownClass {
        let Ok(value) = property(element, PROPERTY_CLASS_NAME) else {
            return KnownClass::Other;
        };
        let inner = unsafe { &value.0.Anonymous.Anonymous };
        if inner.vt != VT_BSTR {
            return KnownClass::Other;
        }
        let name = unsafe { inner.Anonymous.bstrVal };
        if name.is_null() {
            return KnownClass::Other;
        }
        // The length the string says it has, not a search for a zero: a BSTR
        // may carry one inside. The units live as long as `value`, which is
        // cleared when this function returns.
        let length = unsafe { SysStringLen(name) } as usize;
        let units = unsafe { core::slice::from_raw_parts(name, length) };
        known_class(units)
    }

    /// A `VARIANT` this module received, cleared on every path out - a
    /// property UIA does not support comes back as an object reference.
    struct Variant(VARIANT);

    impl Drop for Variant {
        fn drop(&mut self) {
            unsafe { VariantClear(&mut self.0) };
        }
    }

    fn property(element: &Com, id: i32) -> Result<Variant, Unread> {
        let get: unsafe extern "system" fn(Raw, i32, *mut VARIANT) -> HRESULT =
            unsafe { method(element.0, SLOT_GET_CURRENT_PROPERTY_VALUE) };
        let mut value = Variant(VARIANT::default());
        let asked = unsafe { get(element.0, id, &mut value.0) };
        if asked < 0 {
            return Err(unread(asked));
        }
        Ok(value)
    }

    // The tag is checked BEFORE the union is read, and written as a plain `if`
    // on purpose: `then_some` would read the member first and compare after.
    fn int_property(element: &Com, id: i32) -> Result<i32, Unread> {
        let value = property(element, id)?;
        let inner = unsafe { &value.0.Anonymous.Anonymous };
        if inner.vt != VT_I4 {
            return Err(Unread::Other);
        }
        Ok(unsafe { inner.Anonymous.lVal })
    }

    fn bool_property(element: &Com, id: i32) -> Result<bool, Unread> {
        let value = property(element, id)?;
        let inner = unsafe { &value.0.Anonymous.Anonymous };
        if inner.vt != VT_BOOL {
            return Err(Unread::Other);
        }
        Ok(unsafe { inner.Anonymous.boolVal } != 0)
    }

    /// The process of the window that holds the keyboard focus in `thread`, the
    /// thread of `window`, when that window lies inside `window`: a page another
    /// process draws into the window in front. Window handles and a number,
    /// compared and dropped - nothing of what the window shows.
    fn focus_process(window: HWND, thread: u32) -> Option<u32> {
        let mut info = GUITHREADINFO {
            cbSize: core::mem::size_of::<GUITHREADINFO>() as u32,
            ..GUITHREADINFO::default()
        };
        if unsafe { GetGUIThreadInfo(thread, &mut info) } == 0 || info.hwndFocus.is_null() {
            return None;
        }
        if unsafe { GetAncestor(info.hwndFocus, GA_ROOT) } != window {
            return None;
        }
        let mut process = 0u32;
        unsafe { GetWindowThreadProcessId(info.hwndFocus, &mut process) };
        (process != 0).then_some(process)
    }

    pub fn facts(window: WindowRef) -> Result<Facts, Unread> {
        let window = window.0 as usize as HWND;
        let mut process = 0u32;
        let thread = unsafe { GetWindowThreadProcessId(window, &mut process) };
        if process == 0 {
            return Err(Unread::Other);
        }
        let owners = Owners {
            window: process,
            focus: focus_process(window, thread),
        };
        CLIENT.with_borrow_mut(|slot| {
            if slot.is_none() {
                *slot = Client::new();
            }
            slot.as_ref().ok_or(Unread::Other)?.facts(owners)
        })
    }
}

#[cfg(not(windows))]
mod platform {
    use super::{Facts, Unread};
    use crate::WindowRef;

    // UI Automation is the question of Windows: macOS and Linux ask their own
    // (see `focused_input`). `Other` makes the answer `Unknown`, never a claim
    // this build cannot see.
    pub fn facts(_window: WindowRef) -> Result<Facts, Unread> {
        Err(Unread::Other)
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    fn facts(control_type: i32, value: Option<bool>, text: bool) -> Facts {
        Facts {
            control_type,
            value,
            text,
            windowed: false,
            class: KnownClass::Other,
        }
    }

    fn windowed(facts: Facts) -> Facts {
        Facts {
            windowed: true,
            ..facts
        }
    }

    fn of_a_terminal_class(facts: Facts) -> Facts {
        Facts {
            class: KnownClass::Terminal,
            ..facts
        }
    }

    fn of_a_class_closed_to_accessibility(facts: Facts) -> Facts {
        Facts {
            class: KnownClass::ClosedToAccessibility,
            ..facts
        }
    }

    fn of_an_editor_class(facts: Facts) -> Facts {
        Facts {
            class: KnownClass::Editor,
            ..facts
        }
    }

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    const RW: Option<bool> = Some(false);
    const RO: Option<bool> = Some(true);

    #[test]
    fn an_element_is_about_the_window_in_front_only_through_a_process_holding_its_focus() {
        // The host of a page and the engine that draws it (`OBS-264`): the window in
        // front is the host's, the window with the keyboard focus inside it the engine's.
        let page = Owners {
            window: 100,
            focus: Some(200),
        };
        assert!(page.include(100), "the window in front's own element");
        assert!(
            page.include(200),
            "the element of the engine holding the focus"
        );
        assert!(
            !page.include(300),
            "a third process, the focus left elsewhere"
        );
        // No window with the focus inside the window in front: its process alone.
        let alone = Owners {
            window: 100,
            focus: None,
        };
        assert!(alone.include(100));
        assert!(!alone.include(200));
        assert!(!alone.include(0));
    }

    /// The control types, among every type UI Automation defines and a few past
    /// them, whose answer changes with the Text pattern while `asks` says it is
    /// not asked for them - each with every Value pattern and every class list.
    fn text_decides_where_not_asked(asks: impl Fn(i32) -> bool) -> Vec<i32> {
        let mut wrong = Vec::new();
        for control_type in 49_990..50_060 {
            for value in [None, RW, RO] {
                for class in [
                    KnownClass::Other,
                    KnownClass::Terminal,
                    KnownClass::ClosedToAccessibility,
                    KnownClass::Editor,
                    KnownClass::WakingBrowser,
                ] {
                    let with = |text| Facts {
                        control_type,
                        value,
                        text,
                        windowed: false,
                        class,
                    };
                    if !asks(control_type)
                        && classify(&with(true)) != classify(&with(false))
                        && !wrong.contains(&control_type)
                    {
                        wrong.push(control_type);
                    }
                }
            }
        }
        wrong
    }

    #[test]
    fn the_text_pattern_is_asked_for_every_type_whose_answer_reads_it() {
        // Not asked means read as absent. A type whose answer depends on it and
        // is missing from the list would be decided as if it had no Text pattern.
        assert_eq!(
            text_decides_where_not_asked(asks_text_pattern),
            Vec::<i32>::new()
        );
        // The check can fail: a list without `ComboBox` must be caught.
        assert_eq!(
            text_decides_where_not_asked(|control_type| control_type == control::GROUP),
            vec![control::COMBO_BOX]
        );
        // And the list asks nothing the decision does not read.
        for control_type in 49_990..50_060 {
            if asks_text_pattern(control_type) {
                let with = |text| Facts {
                    control_type,
                    value: RW,
                    text,
                    windowed: false,
                    class: KnownClass::Other,
                };
                assert_ne!(
                    classify(&with(true)),
                    classify(&with(false)),
                    "{control_type} is asked for a pattern its answer does not read"
                );
            }
        }
    }

    /// The probe of 2026-09-24, row for row: what UI Automation said with the
    /// probed window in front, and what the focus really was. A change to the
    /// rule that turns any of these around is a change to what was MEASURED.
    #[test]
    fn every_measured_focus_is_answered_as_it_was() {
        use FocusedInput::{ClosedToAccessibility, NotTextField, Terminal, TextField, Unknown};
        let rows: &[(&str, Facts, FocusedInput)] = &[
            // Classic Win32 controls, through WinForms.
            ("edit box", facts(control::EDIT, RW, true), TextField),
            (
                "multi-line edit box",
                facts(control::EDIT, RW, true),
                TextField,
            ),
            (
                "rich edit box",
                facts(control::DOCUMENT, RW, true),
                TextField,
            ),
            // The two read-only rows were `TextField` until 2026-10-27 (`D153`):
            // the reading is the same, the answer follows the Value pattern now.
            (
                "read-only edit box",
                facts(control::EDIT, RO, true),
                Unknown,
            ),
            ("button", facts(control::BUTTON, None, false), NotTextField),
            (
                "check box",
                facts(control::CHECK_BOX, None, false),
                NotTextField,
            ),
            (
                "list view item",
                facts(control::LIST_ITEM, None, false),
                NotTextField,
            ),
            (
                "editable combo box",
                facts(control::EDIT, RW, true),
                TextField,
            ),
            (
                "drop-down list",
                facts(control::COMBO_BOX, RW, false),
                NotTextField,
            ),
            // Recorded as "Slint", but the probe had brought winit's hidden event
            // target to the front, and the focus went there with it. Kept as a
            // reading of a Pane - with the real window in front Slint answers
            // Edit (module text).
            (
                "slint text input",
                facts(control::PANE, None, false),
                Unknown,
            ),
            (
                "slint read-only input",
                facts(control::PANE, None, false),
                Unknown,
            ),
            // Edge (Chromium).
            ("web input", facts(control::EDIT, RW, true), TextField),
            ("web password", facts(control::EDIT, RW, true), TextField),
            (
                "web read-only input",
                facts(control::EDIT, RO, true),
                Unknown,
            ),
            ("web textarea", facts(control::EDIT, RW, true), TextField),
            (
                "web contenteditable",
                facts(control::GROUP, None, true),
                TextField,
            ),
            (
                "web button",
                facts(control::BUTTON, None, false),
                NotTextField,
            ),
            (
                "web link",
                facts(control::HYPERLINK, RO, false),
                NotTextField,
            ),
            (
                "web select",
                facts(control::COMBO_BOX, RW, false),
                NotTextField,
            ),
            (
                "web check box",
                facts(control::CHECK_BOX, RW, false),
                NotTextField,
            ),
            ("web range", facts(control::SLIDER, RW, false), NotTextField),
            (
                "web page, nothing focused",
                facts(control::DOCUMENT, RO, true),
                NotTextField,
            ),
            // The console, and a File Explorer list of files. The console row was
            // `TextField` until 2026-09-24: the same reading comes with a
            // full-screen program running in it (`OBS-141`).
            ("console", facts(control::DOCUMENT, None, true), Unknown),
            (
                "file explorer list",
                facts(control::LIST_ITEM, RW, false),
                NotTextField,
            ),
            // `OBS-141`, 2026-09-24: terminals with a prompt and with `less`
            // running in them - the same reading both times, so the same answer.
            (
                "windows terminal, prompt",
                of_a_terminal_class(facts(control::TEXT, None, true)),
                Terminal,
            ),
            (
                "windows terminal, less",
                of_a_terminal_class(facts(control::TEXT, None, true)),
                Terminal,
            ),
            (
                "vs code terminal, prompt",
                of_a_terminal_class(facts(control::EDIT, RW, true)),
                Terminal,
            ),
            (
                "vs code terminal, less",
                of_a_terminal_class(facts(control::EDIT, RW, true)),
                Terminal,
            ),
            (
                "console, less",
                facts(control::DOCUMENT, None, true),
                Unknown,
            ),
            // `OBS-175`, 2026-10-11: Firefox with "Prevent accessibility
            // services from accessing your browser" on, the focus in a text
            // input of the page - and the window itself is all UI Automation
            // shows. Its patterns and its native handle were not recorded,
            // and neither decides.
            (
                "firefox closed to accessibility, text input",
                of_a_class_closed_to_accessibility(facts(control::WINDOW, None, false)),
                ClosedToAccessibility,
            ),
            // 2026-11-28, Notepad++ 8.9.9.1: its Scintilla text, a bare pane
            // with a window of its own - `Unknown` until that day, never cleared.
            (
                "notepad++ text",
                of_an_editor_class(windowed(facts(control::PANE, None, false))),
                TextField,
            ),
            // The same day, LibreOffice 26.8.2.2: the frame alone, for Writer and
            // Calc alike (`OBS-177`) - asked again, and after a new focus event.
            (
                "libreoffice writer, document",
                windowed(facts(control::WINDOW, None, false)),
                Unknown,
            ),
            (
                "libreoffice calc, cell",
                windowed(facts(control::WINDOW, None, false)),
                Unknown,
            ),
        ];
        for (what, reading, expected) in rows {
            assert_eq!(classify(reading), *expected, "{what}: {reading:?}");
        }
    }

    #[test]
    fn a_terminal_class_is_matched_whole_and_with_case() {
        for measured in TERMINAL_CLASSES {
            assert_eq!(
                known_class(&units(measured)),
                KnownClass::Terminal,
                "{measured}"
            );
        }
        for not_one in [
            "",
            "termcontrol",
            "TermControl2",
            "xterm-helper-textarea ",
            "helper-textarea",
            // The VS Code EDITOR, which is not a terminal - measured 2026-09-24,
            // when the focus left the terminal for it during the probe.
            "native-edit-context",
            "Edit",
        ] {
            assert_eq!(
                known_class(&units(not_one)),
                KnownClass::Other,
                "{not_one:?}"
            );
        }
    }

    #[test]
    fn a_class_closed_to_accessibility_is_matched_whole_and_with_case() {
        for measured in CLOSED_TO_ACCESSIBILITY_CLASSES {
            assert_eq!(
                known_class(&units(measured)),
                KnownClass::ClosedToAccessibility,
                "{measured}"
            );
        }
        for not_one in [
            "mozillawindowclass",
            "MozillaWindowClass ",
            // Firefox's pop-ups and menus have classes of their own, and none
            // was measured as a window closed to accessibility.
            "MozillaDropShadowWindowClass",
            "MozillaDialogClass",
            // `OBS-177`: LibreOffice shows its frame alone too, for a cause
            // that is not a setting - so it stays on no list.
            "SALFRAME",
        ] {
            assert_eq!(
                known_class(&units(not_one)),
                KnownClass::Other,
                "{not_one:?}"
            );
        }
    }

    #[test]
    fn a_class_closed_to_accessibility_counts_only_on_the_window_itself() {
        // Any element can carry a class name - a web page sets them on its
        // own elements - so the class decides only where the window itself
        // holds the focus. Elsewhere the type decides, as it always did.
        assert_eq!(
            classify(&of_a_class_closed_to_accessibility(facts(
                control::WINDOW,
                None,
                false
            ))),
            FocusedInput::ClosedToAccessibility,
            "decided by the type and the class, not by being a window of its own"
        );
        for (control_type, value, text, expected) in [
            (control::EDIT, RW, true, FocusedInput::TextField),
            (control::BUTTON, None, false, FocusedInput::NotTextField),
            (control::DOCUMENT, None, true, FocusedInput::Unknown),
            (control::PANE, None, false, FocusedInput::Unknown),
        ] {
            assert_eq!(
                classify(&of_a_class_closed_to_accessibility(facts(
                    control_type,
                    value,
                    text
                ))),
                expected,
                "control type {control_type}"
            );
        }
        // And a window of any other class is a window nobody recognised.
        assert_eq!(
            classify(&windowed(facts(control::WINDOW, None, false))),
            FocusedInput::Unknown
        );
    }

    #[test]
    fn an_editor_class_is_matched_whole_and_with_case() {
        for measured in EDITOR_CLASSES {
            assert_eq!(
                known_class(&units(measured)),
                KnownClass::Editor,
                "{measured}"
            );
        }
        for not_one in [
            "",
            "scintilla",
            "Scintilla ",
            "ScintillaWindow",
            // LibreOffice stays out (`OBS-177`, module text).
            "SALFRAME",
            "Edit",
        ] {
            assert_eq!(
                known_class(&units(not_one)),
                KnownClass::Other,
                "{not_one:?}"
            );
        }
    }

    #[test]
    fn a_waking_browser_class_is_matched_whole_and_with_case() {
        for measured in WAKING_BROWSER_CLASSES {
            assert_eq!(
                known_class(&units(measured)),
                KnownClass::WakingBrowser,
                "{measured}"
            );
        }
        for not_one in [
            "",
            "view",
            "View ",
            "BrowserView",
            "ContentsWebView",
            "Pane",
        ] {
            assert_eq!(
                known_class(&units(not_one)),
                KnownClass::Other,
                "{not_one:?}"
            );
        }
    }

    #[test]
    fn a_waking_browser_class_decides_nothing_but_the_time_of_the_look() {
        // The placeholder is `Unknown` like any windowless pane, and the class
        // on any other type changes no answer.
        for control_type in 49_990..50_060 {
            for value in [None, RW, RO] {
                for windowed_too in [false, true] {
                    let plain = Facts {
                        control_type,
                        value,
                        text: false,
                        windowed: windowed_too,
                        class: KnownClass::Other,
                    };
                    let placeholder = Facts {
                        class: KnownClass::WakingBrowser,
                        ..plain
                    };
                    assert_eq!(
                        classify(&placeholder),
                        classify(&plain),
                        "{control_type} {value:?} {windowed_too}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_editor_class_makes_a_field_only_of_a_pane_that_is_a_window() {
        let editor = of_an_editor_class(windowed(facts(control::PANE, None, false)));
        assert_eq!(classify(&editor), FocusedInput::TextField);
        // A pane that is not a window is what a waking browser answers, and a
        // page names its own elements as it likes: not an editor.
        assert_eq!(
            classify(&of_an_editor_class(facts(control::PANE, None, false))),
            FocusedInput::Unknown
        );
        // A window of that class without the editor's type is decided by its
        // type, as before the list.
        for (control_type, value, text, expected) in [
            (control::WINDOW, None, false, FocusedInput::Unknown),
            (control::BUTTON, None, false, FocusedInput::NotTextField),
            (control::DOCUMENT, RO, true, FocusedInput::NotTextField),
            (control::EDIT, RO, true, FocusedInput::Unknown),
        ] {
            assert_eq!(
                classify(&of_an_editor_class(windowed(facts(
                    control_type,
                    value,
                    text
                )))),
                expected,
                "control type {control_type}"
            );
        }
        // And a pane with a window of any other class is a pane nobody recognised.
        assert_eq!(
            classify(&windowed(facts(control::PANE, None, false))),
            FocusedInput::Unknown
        );
    }

    #[test]
    fn a_terminal_is_a_terminal_whatever_type_it_reports() {
        // The xterm.js text area is an `Edit`, and an `Edit` is a field
        // everywhere else: the class must be asked before the type.
        for control_type in [control::EDIT, control::TEXT, control::DOCUMENT] {
            assert_eq!(
                classify(&of_a_terminal_class(facts(control_type, RW, true))),
                FocusedInput::Terminal,
                "control type {control_type}"
            );
        }
    }

    #[test]
    fn only_a_type_that_takes_no_text_stops_a_send() {
        // Everything outside the known list is Unknown, including the types a
        // spreadsheet or a custom widget reports - the send goes ahead there.
        for unknown in [
            50001, 50016, 50020, 50025, 50028, 50029, 50032, 50036, 50039, 50040,
        ] {
            assert_eq!(
                classify(&facts(unknown, None, false)),
                FocusedInput::Unknown,
                "control type {unknown}"
            );
        }
        // A type nobody knows yet, from a future version of the platform.
        assert_eq!(classify(&facts(59_999, None, false)), FocusedInput::Unknown);
        // A group or a document with nothing to say is not a claim either way.
        assert_eq!(
            classify(&facts(control::GROUP, None, false)),
            FocusedInput::Unknown
        );
        assert_eq!(
            classify(&facts(control::DOCUMENT, None, false)),
            FocusedInput::Unknown
        );
    }

    #[test]
    fn a_text_control_that_says_it_is_read_only_is_not_claimed() {
        // `D153`: the value goes, the clearing recipe never, and never a
        // refusal. Only a Value pattern that says so counts - one that is
        // missing says nothing about writing.
        for control_type in [control::EDIT, control::GROUP, control::COMBO_BOX] {
            let with = |value| classify(&facts(control_type, value, true));
            assert_eq!(
                with(RO),
                FocusedInput::Unknown,
                "control type {control_type}"
            );
            assert_eq!(
                with(RW),
                FocusedInput::TextField,
                "control type {control_type}"
            );
            assert_eq!(
                with(None),
                FocusedInput::TextField,
                "control type {control_type}"
            );
        }
        // A read-only document is a page, where a letter can be a command of
        // the application under test: that stays a refusal.
        assert_eq!(
            classify(&facts(control::DOCUMENT, RO, true)),
            FocusedInput::NotTextField
        );
    }

    #[test]
    fn no_type_is_both_a_field_and_not_one() {
        // `EDIT`, `DOCUMENT`, `GROUP` and `COMBO_BOX` are decided by their
        // patterns, and the list of types that take no text must not name them,
        // or the order of the match arms would decide instead of the rule.
        for decided_by_patterns in [
            control::EDIT,
            control::DOCUMENT,
            control::GROUP,
            control::COMBO_BOX,
        ] {
            assert!(
                !NOT_TEXT.contains(&decided_by_patterns),
                "{decided_by_patterns}"
            );
        }
        assert!(
            !NOT_TEXT.contains(&control::PANE),
            "Pane is how a waking browser reports a text input"
        );
    }

    /// `tools/sonda-pole/zimne.ps1`, 2026-09-24, every answer that differed:
    /// a fresh Edge gave `Pane` without a window for its first requests, then
    /// the real control. A change to the rule that makes any of these wait, or
    /// stop waiting, is a change to what was MEASURED.
    #[test]
    fn only_a_pane_without_a_window_is_asked_again() {
        let rows: &[(&str, Facts, bool)] = &[
            (
                "fresh Edge, any focus, first 180-220 ms",
                facts(control::PANE, None, false),
                true,
            ),
            (
                "Edge a moment later, button",
                facts(control::BUTTON, None, false),
                false,
            ),
            (
                "Edge a moment later, input",
                facts(control::EDIT, RW, true),
                false,
            ),
            (
                "Slint, first request",
                facts(control::EDIT, RW, true),
                false,
            ),
            (
                "WinForms button",
                windowed(facts(control::BUTTON, None, false)),
                false,
            ),
            (
                "a native pane - a window of its own",
                windowed(facts(control::PANE, None, false)),
                false,
            ),
        ];
        for (what, reading, expected) in rows {
            assert_eq!(worth_a_second_look(reading), *expected, "{what}");
        }
    }

    #[test]
    fn a_waking_provider_is_classified_by_its_first_real_answer() {
        // Pane, Pane, then the button - the order the probe saw. The answer
        // is the button's, so the send is refused instead of typed into it.
        let mut answers = vec![
            facts(control::BUTTON, None, false),
            facts(control::PANE, None, false),
        ];
        let mut asked = 0;
        let settled = settle(
            facts(control::PANE, None, false),
            || {
                asked += 1;
                answers.pop().ok_or(Unread::Other)
            },
            || 0,
        )
        .expect("every read succeeded");
        assert_eq!(asked, 2);
        assert_eq!(classify(&settled), FocusedInput::NotTextField);
    }

    #[test]
    fn a_pane_that_stays_a_pane_is_unknown_when_the_time_is_up() {
        assert_eq!(SECOND_LOOK_MS, 500, "the steps below are counted for it");
        let mut asked = 0;
        let mut now = 0;
        let settled = settle(
            facts(control::PANE, None, false),
            || {
                asked += 1;
                Ok::<_, Unread>(facts(control::PANE, None, false))
            },
            || {
                let then = now;
                now += 200;
                then
            },
        )
        .expect("every read succeeded");
        assert_eq!(asked, 3, "asked again at 0, 200 and 400 ms, not at 600");
        assert_eq!(classify(&settled), FocusedInput::Unknown);
    }

    /// How many times `first`, answering the same forever, is asked again
    /// when the clock moves `step` per look.
    fn looks_while_it_stays(first: Facts, step: u64) -> u64 {
        let mut asked = 0;
        let mut now = 0;
        let settled = settle(
            first,
            || {
                asked += 1;
                Ok::<_, Unread>(first)
            },
            || {
                let then = now;
                now += step;
                then
            },
        )
        .expect("every read succeeded");
        assert_eq!(settled, first);
        asked
    }

    #[test]
    fn the_browser_placeholder_is_asked_longer_than_any_other_pane() {
        let pane = facts(control::PANE, None, false);
        let placeholder = Facts {
            class: KnownClass::WakingBrowser,
            ..pane
        };
        assert_eq!(looks_while_it_stays(pane, 100), SECOND_LOOK_MS / 100);
        assert_eq!(
            looks_while_it_stays(placeholder, 100),
            WAKING_BROWSER_LOOK_MS / 100
        );
        // A window of its own is not a placeholder, whatever its class.
        assert_eq!(looks_while_it_stays(windowed(placeholder), 100), 0);
        assert_eq!(classify(&placeholder), FocusedInput::Unknown);
    }

    #[test]
    fn a_browser_that_wakes_after_the_short_look_is_still_refused_on_a_button() {
        // 2026-12-16, Edge 159 on a slow machine: the placeholder, and the
        // button 1.8 s after the first answer. Asked for the short look only,
        // the same press sends into the button.
        let placeholder = Facts {
            class: KnownClass::WakingBrowser,
            ..facts(control::PANE, None, false)
        };
        let run = |first: Facts| {
            // Both closures see the clock: the browser answers by it.
            let now = std::cell::Cell::new(0);
            let settled = settle(
                first,
                || {
                    Ok::<_, Unread>(if now.get() >= 1800 {
                        facts(control::BUTTON, None, false)
                    } else {
                        first
                    })
                },
                || {
                    let then = now.get();
                    now.set(then + LOOK_STEP_MS);
                    then
                },
            )
            .expect("every read succeeded");
            classify(&settled)
        };
        assert_eq!(run(placeholder), FocusedInput::NotTextField);
        // The canary: the same browser seen as any other pane gives up first.
        assert_eq!(
            run(facts(control::PANE, None, false)),
            FocusedInput::Unknown
        );
    }

    #[test]
    fn an_answer_that_needs_no_second_look_is_not_asked_again() {
        let mut asked = 0;
        let settled = settle(
            facts(control::EDIT, RW, true),
            || {
                asked += 1;
                Err(Unread::Other)
            },
            || 0,
        );
        assert_eq!(asked, 0);
        assert_eq!(settled, Ok(facts(control::EDIT, RW, true)));
        // A window of its own is a native pane, not a waking provider.
        let native = windowed(facts(control::PANE, None, false));
        assert_eq!(settle(native, || Err(Unread::Other), || 0), Ok(native));
    }

    #[test]
    fn a_read_that_fails_during_the_second_look_is_unknown() {
        // The focus left the window while the browser was waking up: nothing
        // is known about where it went, so nothing is claimed.
        let settled = settle(
            facts(control::PANE, None, false),
            || Err(Unread::Other),
            || 0,
        );
        assert_eq!(answer(settled), FocusedInput::Unknown);
    }

    #[test]
    fn only_a_request_that_ran_out_of_time_is_unanswered() {
        // `OBS-258`: the person is told the application did not answer in
        // time, and only when the code says so. A request refused at once -
        // the element has gone, the provider failed - is about no time.
        assert_eq!(unread_of(UIA_E_TIMEOUT), Unread::Late);
        for refused in [
            0x8004_0201_u32, // UIA_E_ELEMENTNOTAVAILABLE
            0x8000_4005,     // E_FAIL
            0x8007_0005,     // E_ACCESSDENIED
            0x8001_010E,     // RPC_E_WRONG_THREAD
        ] {
            assert_eq!(unread_of(refused), Unread::Other, "{refused:#x}");
        }
        assert_eq!(answer(Err(Unread::Late)), FocusedInput::Unanswered);
        assert_eq!(answer(Err(Unread::Other)), FocusedInput::Unknown);
        assert_eq!(
            answer(Ok(facts(control::EDIT, RW, true))),
            FocusedInput::TextField
        );
        // A second look that runs out of time is the same as a first one.
        let settled = settle(
            facts(control::PANE, None, false),
            || Err(Unread::Late),
            || 0,
        );
        assert_eq!(answer(settled), FocusedInput::Unanswered);
    }

    #[cfg(windows)]
    #[test]
    fn the_control_type_numbers_are_the_platform_s() {
        use windows_sys::Win32::UI::Accessibility as uia;
        let pairs = [
            (control::BUTTON, uia::UIA_ButtonControlTypeId),
            (control::CHECK_BOX, uia::UIA_CheckBoxControlTypeId),
            (control::COMBO_BOX, uia::UIA_ComboBoxControlTypeId),
            (control::EDIT, uia::UIA_EditControlTypeId),
            (control::HYPERLINK, uia::UIA_HyperlinkControlTypeId),
            (control::IMAGE, uia::UIA_ImageControlTypeId),
            (control::LIST_ITEM, uia::UIA_ListItemControlTypeId),
            (control::LIST, uia::UIA_ListControlTypeId),
            (control::MENU, uia::UIA_MenuControlTypeId),
            (control::MENU_BAR, uia::UIA_MenuBarControlTypeId),
            (control::MENU_ITEM, uia::UIA_MenuItemControlTypeId),
            (control::PROGRESS_BAR, uia::UIA_ProgressBarControlTypeId),
            (control::RADIO_BUTTON, uia::UIA_RadioButtonControlTypeId),
            (control::SCROLL_BAR, uia::UIA_ScrollBarControlTypeId),
            (control::SLIDER, uia::UIA_SliderControlTypeId),
            (control::STATUS_BAR, uia::UIA_StatusBarControlTypeId),
            (control::TAB, uia::UIA_TabControlTypeId),
            (control::TAB_ITEM, uia::UIA_TabItemControlTypeId),
            (control::TOOL_BAR, uia::UIA_ToolBarControlTypeId),
            (control::TOOL_TIP, uia::UIA_ToolTipControlTypeId),
            (control::TREE, uia::UIA_TreeControlTypeId),
            (control::TREE_ITEM, uia::UIA_TreeItemControlTypeId),
            (control::GROUP, uia::UIA_GroupControlTypeId),
            (control::TEXT, uia::UIA_TextControlTypeId),
            (control::THUMB, uia::UIA_ThumbControlTypeId),
            (control::DOCUMENT, uia::UIA_DocumentControlTypeId),
            (control::SPLIT_BUTTON, uia::UIA_SplitButtonControlTypeId),
            (control::WINDOW, uia::UIA_WindowControlTypeId),
            (control::PANE, uia::UIA_PaneControlTypeId),
            (control::HEADER, uia::UIA_HeaderControlTypeId),
            (control::HEADER_ITEM, uia::UIA_HeaderItemControlTypeId),
            (control::TITLE_BAR, uia::UIA_TitleBarControlTypeId),
            (control::SEPARATOR, uia::UIA_SeparatorControlTypeId),
        ];
        for (ours, platform) in pairs {
            assert_eq!(ours, platform);
        }
        let properties = [
            (platform::PROPERTY_PROCESS_ID, uia::UIA_ProcessIdPropertyId),
            (
                platform::PROPERTY_CONTROL_TYPE,
                uia::UIA_ControlTypePropertyId,
            ),
            (platform::PROPERTY_CLASS_NAME, uia::UIA_ClassNamePropertyId),
            (
                platform::PROPERTY_NATIVE_WINDOW_HANDLE,
                uia::UIA_NativeWindowHandlePropertyId,
            ),
            (
                platform::PROPERTY_IS_TEXT_PATTERN_AVAILABLE,
                uia::UIA_IsTextPatternAvailablePropertyId,
            ),
            (
                platform::PROPERTY_IS_VALUE_PATTERN_AVAILABLE,
                uia::UIA_IsValuePatternAvailablePropertyId,
            ),
            (
                platform::PROPERTY_VALUE_IS_READ_ONLY,
                uia::UIA_ValueIsReadOnlyPropertyId,
            ),
        ];
        for (ours, platform) in properties {
            assert_eq!(ours, platform);
        }
        assert_eq!(UIA_E_TIMEOUT, uia::UIA_E_TIMEOUT);
    }

    #[test]
    fn a_window_that_does_not_exist_is_unknown() {
        // A null handle has no process behind it, so no element can belong to
        // it: the answer must be `Unknown`, and the call must come back.
        assert_eq!(focused_input(WindowRef(0)), FocusedInput::Unknown);
    }

    #[test]
    fn the_client_answers_where_the_route_exists() {
        // The whole COM path on this machine, against whatever is in front:
        // any of the six answers is fine, a crash or a hang is not. Asked
        // twice, so the kept client is exercised as well as the new one.
        if !crate::can_send() {
            return;
        }
        if let Some(window) = crate::foreground_window() {
            let _ = focused_input(window);
            let _ = focused_input(window);
        }
    }
}
