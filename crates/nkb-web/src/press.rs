//! One press of the extension: the program's loop, [`AdvanceSequence`], run
//! once over the page's field and handed back as the session it leaves.
//!
//! # The same loop, put back where it stood
//!
//! The extension's script ends with the page it runs in, so the loop does not
//! outlive a press. Each press builds it again from the settings and the
//! session - the pack chosen, then the place kept for that pack and version
//! ([`AdvanceSequence::resume`]) - acts once, and keeps the place it leaves.
//! What a press does is the program's: the same events, the same end of a
//! pack said before it starts over, the same refusals. No second copy of the
//! walk exists (`D8`, `D209`).
//!
//! # The ports, in a browser
//!
//! The direct route is the field ([`Field`]): its target is whether something
//! that takes typing holds the focus, its delivery the typing, which the field
//! does at once and whole. No key is pressed: the field is replaced or typed
//! into at the cursor by the field itself, so the loop clears nothing
//! (`Clearing::Keep`). There is no clipboard mode. The report block goes to
//! the clipboard beside the press ([`report_to_copy`]): a browser's clipboard
//! answers later than a press returns.
//!
//! What the field kept is compared with the value here, with the comparer of
//! the core ([`nkb_core::kept`]), and only the verdict is kept: what a field
//! holds never leaves the press.
//!
//! # The report block, from the page
//!
//! The loop writes the block through its port of words ([`ReportText`]), as
//! in the program. The extension's port ([`InPage`]) writes the program's
//! lines with what the press knows of the page in place of what the program
//! reads of a window: the browser, the page, the field's label and element,
//! how the value went in and what the field kept (`D209`, plan 3.1).

use std::cell::RefCell;
use std::sync::atomic::AtomicBool;

use nkb_adapters::boundary_text::EnglishBoundary;
use nkb_adapters::i18n::browser::{
    self, BrowserLabel, FieldRefusal, browser_label, cut_notes, declares, fails, field_refusal,
    kept_pill, kept_sentence, page_note, page_text, transformed, typed_into,
};
use nkb_adapters::i18n::{
    PaletteLabel, counts, label, not_guaranteed, preview_line, rule_side, shape_line, warnings,
};
use nkb_adapters::report_text::{
    InBrowser, PageElement, Put, report_text, report_text_in_browser, with_line_ends,
};
use nkb_adapters::typeface::SHIPPED;
use nkb_adapters::{FolderCatalogue, TomlPackFormat};
use nkb_app::PackCatalogue;
use nkb_app::advance_sequence::{AdvanceSequence, ChooseError, Message, Ports, RuleSide, Sent};
use nkb_app::ports::{
    Availability, Clipboard, ClipboardError, Clock, Delivered, DeliveryError, Following, History,
    KeystrokeError, KeystrokeSender, Progress, ReportText, TargetInspector, TargetRef,
    ValueDelivery, Waiting,
};
use nkb_app::send_value::{Clearing, ValueFacts};
use nkb_core::boundary::FieldRule;
use nkb_core::calendar::Day;
use nkb_core::hotkeys::HotkeyAction;
use nkb_core::kept::Kept;
use nkb_core::keys::KeyChord;
use nkb_core::report::{ControlKind, ReportBlock, Target};
use nkb_core::text::{SHOWN_NAME, shown_prose};
use nkb_core::typeface::outside_guarantee;

use crate::field::{Field, Typed, judged};
use crate::imported::Packs;
use crate::model::{KeptShown, Pill, Said, SentValue, Tone, pieces};
use crate::state::{LastSent, Place, Session, Settings, Way};

/// Today, as the browser's clock gave it to the press.
#[derive(Debug)]
struct Today(Day);

impl Clock for Today {
    fn today(&self) -> Day {
        self.0
    }
}

/// The sequence as it stands between two presses, put back.
pub struct Held {
    pub advance: AdvanceSequence,
    pub pack: String,
    pub version: String,
    /// The pack the settings name, when it is not offered or does not load
    /// and the first pack stands in its place - with whether it is there and
    /// does not load.
    pub gone: Option<(String, bool)>,
    /// The rule the values in use were made for, when no pack is in use.
    pub made: Option<FieldRule>,
}

/// Builds the sequence from what the extension keeps: the values of the rule
/// the place was kept in, or else the pack the settings name from `packs`, or
/// the first built-in pack, at the place the session kept for that pack and
/// version. `None` only for an extension with no pack at all.
pub fn held(
    settings: &Settings,
    packs: &FolderCatalogue,
    place: Option<&Place>,
    today: Day,
) -> Option<Held> {
    let mut advance = AdvanceSequence::new(Box::new(Today(today)));
    let made = place.and_then(|place| place.made);
    let mut gone = None;
    if let Some(rule) = made {
        advance.choose_rule(rule, &EnglishBoundary);
    } else if let Some(pack) = &settings.pack
        && let Err(why) = advance.choose_pack(packs, &TomlPackFormat, pack)
    {
        gone = Some((pack.clone(), why != ChooseError::NotFound));
    }
    if advance.pack_id().is_none() {
        // The first pack of the list that loads. A pack of the imported
        // folder in the place of the first one is that first one, and when it
        // does not load, the built-in pack behind it is not taken instead
        // (`D173`): the next one is, and the panel says why.
        for (at, listed) in packs.list().ok()?.into_iter().enumerate() {
            if advance
                .choose_pack(packs, &TomlPackFormat, &listed.id)
                .is_ok()
            {
                break;
            }
            if at == 0 && gone.is_none() {
                gone = Some((listed.id, true));
            }
        }
    }
    let pack = advance.pack_id()?.to_owned();
    let version = advance.pack_version()?.to_owned();
    if let Some(place) = place.filter(|place| place.pack == pack && place.version == version) {
        advance.resume(place.position);
    }
    // No key is pressed in a page: the field itself types in place of what it
    // holds, or at the cursor, as the settings say.
    advance.set_clearing(Clearing::Keep);
    Some(Held {
        advance,
        pack,
        version,
        gone,
        made,
    })
}

/// What came of one typing into the field: what the field answered and, for
/// a field that is read, what it kept of the value.
pub(crate) struct FieldResult {
    pub typed: Typed,
    pub kept: Option<Kept>,
}

/// The field as the loop's direct route.
struct Route<'a> {
    field: &'a dyn Field,
    way: Way,
    refused: RefCell<Option<FieldRefusal>>,
    result: RefCell<Option<FieldResult>>,
}

/// The one target a page has: the field with the focus.
const THE_FIELD: TargetRef = TargetRef(1);

impl ValueDelivery for Route<'_> {
    fn availability(&self) -> Availability {
        Availability::Ready
    }

    fn target(&self) -> Option<TargetRef> {
        match self.field.focus() {
            Ok(()) => Some(THE_FIELD),
            Err(refusal) => {
                *self.refused.borrow_mut() = Some(refusal);
                None
            }
        }
    }

    fn deliver(
        &self,
        text: &str,
        _target: TargetRef,
        _halt: &AtomicBool,
        _progress: &mut dyn FnMut(Progress),
    ) -> Result<Delivered, DeliveryError> {
        let mut typed = self.field.type_text(text, self.way);
        // Compared once and dropped: only the verdict outlives the press.
        let kept = judged(text, &typed);
        typed.held = None;
        typed.before = None;
        *self.result.borrow_mut() = Some(FieldResult { typed, kept });
        Ok(Delivered {
            utf16_units: text.encode_utf16().count(),
            following: Following::Application,
        })
    }
}

/// A route the loop never takes in a browser: there is no clipboard mode,
/// and no key is pressed.
struct Nowhere;

const NOWHERE: &str = "browser";

impl ValueDelivery for Nowhere {
    fn availability(&self) -> Availability {
        Availability::Unavailable {
            reason: NOWHERE.to_owned(),
        }
    }

    fn target(&self) -> Option<TargetRef> {
        None
    }

    fn deliver(
        &self,
        _text: &str,
        _target: TargetRef,
        _halt: &AtomicBool,
        _progress: &mut dyn FnMut(Progress),
    ) -> Result<Delivered, DeliveryError> {
        Err(DeliveryError::Unsupported {
            system: NOWHERE.to_owned(),
        })
    }
}

impl KeystrokeSender for Nowhere {
    fn send_keystrokes(
        &self,
        _chords: &[KeyChord],
        _target: TargetRef,
        _halt: &AtomicBool,
        _waiting: &mut dyn FnMut(Waiting),
    ) -> Result<(), KeystrokeError> {
        Err(KeystrokeError::Unsupported {
            system: NOWHERE.to_owned(),
        })
    }
}

impl Clipboard for Nowhere {
    fn put_text(&self, _text: &str, _history: History) -> Result<(), ClipboardError> {
        Err(ClipboardError::Failed {
            detail: NOWHERE.to_owned(),
        })
    }
}

/// Where a typed value went, for the report block: the page, in the place of
/// the program's name, and a text field.
struct Page<'a>(&'a str);

impl TargetInspector for Page<'_> {
    fn inspect(&self, _target: TargetRef) -> Target {
        Target {
            program: (!self.0.is_empty()).then(|| self.0.to_owned()),
            field: ControlKind::TextField,
        }
    }
}

/// What the tester pressed, where.
pub struct Pressed<'a> {
    pub action: HotkeyAction,
    pub field: &'a dyn Field,
    /// The page's origin and path, as the background read it from the tab.
    pub page: &'a str,
    /// The browser and its major version, as the background read them.
    pub browser: &'a str,
    /// The packs the press may type from.
    pub packs: &'a Packs,
    pub today: Day,
}

/// The extension's words for the report block: the program's block, with what
/// the press learned of the page and the field.
struct InPage<'a> {
    route: &'a Route<'a>,
    pressed: &'a Pressed<'a>,
}

impl ReportText for InPage<'_> {
    fn report_text(&self, block: &ReportBlock) -> String {
        // The loop asks for the block only after the field took the value, so
        // the field's answer is there. Without it, the program's block is
        // still true of the value.
        let text = self.route.result.borrow().as_ref().map_or_else(
            || report_text(block),
            |result| {
                let at = (self.pressed.page, self.pressed.browser);
                report_text_in_browser(block, &in_browser(result, self.route.way, at))
            },
        );
        // The session keeps the block with line feeds, whatever system this
        // module was built for: the browser's system is known only when the
        // block goes to the clipboard (`report_to_copy`), and a test built for
        // Windows shows the panel the browser shows.
        with_line_ends(&text, false)
    }
}

/// What the block says of the page and the field, from what came of the
/// typing, on the page and in the browser `at` names.
pub(crate) fn in_browser(result: &FieldResult, way: Way, at: (&str, &str)) -> InBrowser {
    let typed = &result.typed;
    let about = &typed.about;
    let attributes = [("id", &about.id), ("name", &about.name)]
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| (name, value.clone()))
        .chain(typed.declared.all.iter().cloned())
        .collect();
    InBrowser {
        browser: at.1.to_owned(),
        page: at.0.to_owned(),
        element: PageElement {
            tag: about.tag.clone(),
            kind: if about.tag == "input" {
                typed.kind.clone()
            } else {
                String::new()
            },
            editable: typed.kind == "editable",
            attributes,
            label: about.label.clone(),
        },
        put: match (typed.set, way) {
            (true, _) => Put::Set,
            (false, Way::Replace) => Put::InPlaceOfAll,
            (false, Way::Insert) => Put::AtCursor,
        },
        heard: typed.heard,
        kept: result.kept,
        failed: typed.failed.clone(),
        transform: about.transform.clone(),
        said: typed.said.clone(),
        no_answer: typed.no_answer,
    }
}

/// One press: the session it leaves, from the settings and the session it
/// found. What the press said replaces what the last one said.
pub fn press(settings: &Settings, session: Session, pressed: &Pressed<'_>) -> Session {
    if pressed.action == HotkeyAction::CopyReport {
        return report_said(session);
    }
    let Some(mut held) = held(
        settings,
        pressed.packs.catalogue(),
        session.place.as_ref(),
        pressed.today,
    ) else {
        return said(session, vec![browser::said(&Message::NoPack)]);
    };
    let route = Route {
        field: pressed.field,
        way: settings.way,
        refused: RefCell::new(None),
        result: RefCell::new(None),
    };
    let halt = AtomicBool::new(false);
    let words = InPage {
        route: &route,
        pressed,
    };
    let ports = Ports {
        direct: &route,
        by_clipboard: &Nowhere,
        keys: &Nowhere,
        inspector: &Page(pressed.page),
        clipboard: &Nowhere,
        report_text: &words,
        progress: &|_| {},
        waiting: &|_| {},
        halt: &halt,
    };
    let outcome = held.advance.on_action(pressed.action, &ports);
    let refused = route.refused.take();
    let sentences: Vec<String> = outcome
        .messages
        .iter()
        .map(|message| match (message, &refused) {
            (Message::NoTarget, Some(refusal)) => field_refusal(refusal),
            _ => browser::said(message),
        })
        .collect();
    let last = match (outcome.sent, route.result.take()) {
        (Some(sent), Some(result)) => Some(last_sent(&held, &sent, &result, settings.way, pressed)),
        _ => session.last,
    };
    Session {
        place: Some(Place {
            pack: held.pack,
            version: held.version,
            position: outcome.sequence.position,
            made: held.made,
        }),
        last,
        said: sentences.into_iter().map(Said::plain).collect(),
    }
}

/// The session with what was said replaced.
pub fn said(session: Session, sentences: Vec<String>) -> Session {
    Session {
        said: sentences.into_iter().map(Said::plain).collect(),
        ..session
    }
}

/// What a press of "copy report block" says before the script copies it:
/// that the block of the last value is copied, or that nothing went out yet.
/// The script says otherwise with [`report_failed`] when the browser refuses.
fn report_said(session: Session) -> Session {
    let message = match &session.last {
        Some(last) => Message::ReportCopied {
            name: last.shown.name.clone(),
        },
        None => Message::NothingToReport,
    };
    said(session, vec![browser::said(&message)])
}

/// The report block of the value that went out last, as it was when it went
/// out: what the script puts on the clipboard.
pub fn report_to_copy(session: &Session) -> Option<&str> {
    session.last.as_ref().map(|last| last.report.as_str())
}

/// The browser did not take the report block, in its own words.
pub fn report_failed(session: Session, detail: &str) -> Session {
    said(session, vec![browser::report_not_copied(detail)])
}

/// The browser did not take a value the panel's Copy button copies, in its
/// own words.
pub fn copy_failed(session: Session, detail: &str) -> Session {
    said(session, vec![browser::value_not_copied(detail)])
}

/// A Copy button of the panel found no text for its value: the pack is not in
/// the packs any more, or not at the version the value went out of. Said in
/// the palette's words, so a click is never a silence.
pub fn copy_gone(session: Session) -> Session {
    said(session, vec![browser::said(&Message::CopyGone)])
}

/// The value that went out, and the band the panel shows of it, said now.
fn last_sent(
    held: &Held,
    sent: &Sent,
    result: &FieldResult,
    way: Way,
    pressed: &Pressed<'_>,
) -> LastSent {
    LastSent {
        pack: sent.key.pack.clone(),
        version: held.version.clone(),
        value: sent.key.value.clone(),
        day: pressed.today.days_since_1970(),
        reference: sent.facts.reference.clone(),
        made: held.made,
        shown: shown(
            &Went {
                facts: &sent.facts,
                offensive: sent.offensive,
                side: sent.side,
                utf16_units: sent.utf16_units,
            },
            result,
            typed_into(&result.typed.kind, &result.typed.about.label, pressed.page),
            // Said after a press alone: what a check of a whole form
            // replaced can be put back.
            way == Way::Replace && !result.typed.set && !result.typed.no_answer,
        ),
        report: sent.report.clone().unwrap_or_default(),
    }
}

/// The value that went out, as its band says it.
pub(crate) struct Went<'a> {
    pub facts: &'a ValueFacts,
    pub offensive: bool,
    pub side: Option<RuleSide>,
    pub utf16_units: usize,
}

/// The band of the value that went out into the field `target` names, every
/// line finished. `replaced` where it took the place of what the tester had
/// there.
pub(crate) fn shown(
    sent: &Went<'_>,
    result: &FieldResult,
    target: String,
    replaced: bool,
) -> SentValue {
    let (line, elided) = preview_line(&sent.facts.preview);
    // The panel draws the preview in the typeface the palette carries, and
    // names, as the palette does, what it does not draw by itself - measured on
    // the line drawn, where an elided character never reaches the screen.
    let outside = not_guaranteed(&outside_guarantee(&line, &SHIPPED)).unwrap_or_default();
    let shape = shape_line(&sent.facts.shape);
    let facts = [elided, outside, shape]
        .into_iter()
        .filter(|fact| !fact.is_empty())
        .collect();
    let mut pills = Vec::new();
    if sent.offensive {
        pills.push(Pill::new(label(PaletteLabel::Offensive), Tone::Risk));
    }
    // Not a risk on any side: outside the rule is what the value is for.
    pills.extend(
        sent.side
            .map(|side| Pill::new(rule_side(side), Tone::Plain)),
    );
    if sent.facts.warnings > 0 {
        pills.push(Pill::new(&warnings(sent.facts.warnings), Tone::Risk));
    }
    if replaced {
        pills.push(Pill::new(
            browser_label(BrowserLabel::Replaced),
            Tone::Plain,
        ));
    }
    SentValue {
        name: shown_prose(&sent.facts.name, SHOWN_NAME),
        target,
        preview: pieces(&line),
        facts,
        lines: vec![
            sent.facts.reference.clone(),
            counts(
                sent.facts.graphemes,
                sent.facts.code_points,
                sent.facts.bytes,
                sent.utf16_units,
            ),
        ],
        pills,
        kept: Some(kept_shown(result)),
    }
}

/// What the field kept, with what the page declares about it and what the
/// browser's own checks say.
pub(crate) fn kept_shown(result: &FieldResult) -> KeptShown {
    let typed = &result.typed;
    if typed.no_answer {
        return KeptShown {
            pill: Pill::new(browser_label(BrowserLabel::NoAnswer), Tone::Risk),
            sentence: browser_label(BrowserLabel::NoAnswerSentence).to_owned(),
            notes: Vec::new(),
            page: String::new(),
        };
    }
    let (pill, sentence, mut notes) = match &result.kept {
        Some(kept) => {
            let (text, risk) = kept_pill(kept);
            let notes = match kept {
                Kept::CutAtLimit(cut) | Kept::Cut(cut) => cut_notes(cut),
                _ => Vec::new(),
            };
            (
                Pill::new(text, if risk { Tone::Risk } else { Tone::Ok }),
                kept_sentence(kept),
                notes.into_iter().map(str::to_owned).collect(),
            )
        }
        None => (
            Pill::new(browser_label(BrowserLabel::Unread), Tone::Plain),
            browser_label(BrowserLabel::UnreadSentence).to_owned(),
            Vec::new(),
        ),
    };
    if typed.set {
        notes.push(browser_label(BrowserLabel::SetNotTyped).to_owned());
    } else if !typed.heard {
        notes.push(browser_label(BrowserLabel::NotHeard).to_owned());
    }
    if !typed.declared.all.is_empty() {
        let items: Vec<String> = typed
            .declared
            .all
            .iter()
            .map(|(name, value)| {
                if value.is_empty() {
                    (*name).to_owned()
                } else {
                    format!("{name} {}", page_text(value))
                }
            })
            .collect();
        notes.push(declares(&items));
    }
    notes.extend(fails(&typed.failed, &typed.message));
    notes.extend(transformed(&typed.about.transform));
    KeptShown {
        pill,
        sentence,
        notes,
        page: page_note(&typed.said).unwrap_or_default(),
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests;
