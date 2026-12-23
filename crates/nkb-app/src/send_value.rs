//! Putting one value of one pack into whatever field has the focus.
//!
//! This is the use case behind `nkb send`, and the first one in the project that
//! reaches outside the process to something that is not a file. The value comes
//! from a pack of the catalogue, or from the values made for a limit
//! ([`MadeSet`], `D178`) - the same set the palette walks.
//!
//! # Clearing the field first, and what that costs
//!
//! `ux-spec.md` 4: clearing is the ONLY place where the tool sends keystrokes
//! that are not the value, and it is done within the line - `Home`,
//! `Shift+End`, `Delete` - never with "select all", which in many applications
//! reaches past the field. The recipe is data in `nkb_core::keys`, the presses
//! go through `KeystrokeSender`, and this function is the one door through
//! which that port is called (architektura.md 5, guarded by
//! `tests/keystrokes_have_named_doors.rs`).
//!
//! The order matters and is fixed here: the value is BUILT before the field is
//! touched, so a value the format refuses (`E026`) refuses before a single key
//! goes out. Then the clearing keys. Then the value. If clearing does not go
//! through, the value is NOT sent - a half-cleared field with a whole value on
//! top of it is the worst of both outcomes, and the caller is told which half
//! happened.
//!
//! # What it still does NOT do
//!
//! - it does not ask before clearing a multi-line field. The recipe clears the
//!   current line only, which is the safe direction, and the question belongs
//!   to the palette (`ux-spec.md` 4, answer 2).
//! - it does not check what the target is. `product-spec.md` 10.1 requires the
//!   application name and window title before every insert, and that needs
//!   `TargetInspector` and the `WindowTitle` type - a separate piece, because
//!   the type is what keeps titles out of the log.
//! - it does not read the target itself. The caller reads it once, when the
//!   send begins, and every key of the send - the clearing and the value - is
//!   aimed at that window: one that came to the front in its place gets nothing
//!   (`D148`). Watching the window between keys (`W2`) and `Escape` (`W3`) are
//!   the route's, and nothing is written to a session file (`W4`).
//!
//! Every one of those belongs to a later piece of step 3, and saying which
//! parts are missing is untouchable rule 1 applied to a use case.

use std::sync::atomic::AtomicBool;

use crate::made_set::MadeSet;
use crate::ports::{
    Availability, DeliveryError, Following, KeystrokeError, KeystrokeSender, PackFormat,
    PackSource, Progress, SourceError, StopReason, TargetRef, ValueDelivery, Waiting,
};
use nkb_core::calendar::Day;
use nkb_core::keys::line_clearing_recipe;
use nkb_core::metrics::TextMetrics;
use nkb_core::pack::{Pack, PackValue};
use nkb_core::preview::{ShapeFact, ValuePreview, preview_of, shape};
use nkb_core::substitutions::Substitutions;
use nkb_core::value::{ValueBody, ValueProblem};

/// Whether the field is cleared before the value goes in. Defined beside the
/// ports since it became a setting the tester keeps (`D101`), and named here
/// too, where every caller of [`deliver_value`] has always found it.
pub use crate::ports::Clearing;

/// What became of the clearing that goes before a value.
///
/// Three states rather than a flag, because "not asked" and "asked and left
/// out" are different news for a tester: the second one means the value went
/// on top of whatever the field held although clearing was requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearingOutcome {
    /// Clearing was not asked for, or the route presses no keys.
    NotAsked,
    /// The clearing keys went out before the value.
    Done,
    /// Clearing was asked for and left out, with no key pressed. The value went
    /// on top of what the field held, and the reason says why.
    Skipped(SkipReason),
}

/// Why clearing was left out. A reason each, because the tester is told a
/// different true sentence for each: a focus the system does not describe as a
/// field, one it does while the tool still keeps the keys out, a window that
/// shows nothing inside it for a cause the tester can change, and a focus the
/// system did not identify in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// The focus could not be confirmed as a text field (`D76`).
    Unconfirmed,
    /// The focus is a terminal, where the clearing keys go to the program
    /// running in it (`OBS-141`).
    Terminal,
    /// The focus is a window closed to accessibility - Firefox with its
    /// accessibility services kept out (`D125`).
    ClosedToAccessibility,
    /// The system did not identify the focus in time (`OBS-258`).
    Unanswered,
    /// This system types, and this build cannot press the clearing keys on it.
    NoClearingKeys,
}

/// Where the value to send is taken from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted<'a> {
    /// A pack of the catalogue, by its identifier: read and checked when the
    /// send begins.
    Pack(&'a str),
    /// The values made for a limit (`D178`): nothing to read and nothing that
    /// could be refused.
    Made(&'a MadeSet),
}

/// What to send: which value of which pack, where, and whether to clear first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendRequest<'a> {
    pub wanted: Wanted<'a>,
    /// Counted from one, in the pack's own order - see [`send_value`].
    pub position: usize,
    pub clearing: Clearing,
    /// Today in UTC, from the clock port: the day a `next-date` value is
    /// worked out for.
    pub on: Day,
    /// The window the value is meant for: what the route named as its target
    /// when the person was told where the value goes. Every key of the send is
    /// aimed at it (`D148`).
    pub target: TargetRef,
}

/// What a value goes by: the route that types it, the keys that clear the line
/// first, and the flag that stops both before their next key (R03, the palette
/// closing). One argument rather than three, for the same reason as [`Chosen`].
#[derive(Clone, Copy)]
pub struct Means<'a> {
    pub delivery: &'a dyn ValueDelivery,
    pub keys: &'a dyn KeystrokeSender,
    pub halt: &'a AtomicBool,
}

/// One value of a pack held in memory, chosen to go out on a given day.
///
/// One argument rather than four, because they travel together into every send
/// and a send already takes as many as the ceiling allows (`D113`).
#[derive(Debug, Clone, Copy)]
pub struct Chosen<'a> {
    pub pack: &'a Pack,
    pub value: &'a PackValue,
    /// Warnings the pack carried. It loaded anyway - warnings never block - but
    /// a send should not hide them.
    pub warnings: usize,
    /// Today in UTC: the day a `next-date` value is worked out for.
    pub on: Day,
}

/// What a person is told about the value a send was about, whether all of it
/// arrived or not.
///
/// One name for the set, because two outcomes carry it: a value that arrived
/// whole and a value that stopped part-way. Until `OBS-126` only the first did,
/// so the palette kept the value BEFORE on screen beside a sentence about an
/// interruption, while the report block described the interrupted one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueFacts {
    /// `pack-id/value-id`, the same shape `emit` prints.
    pub reference: String,
    pub name: String,
    /// Clusters, as a person sees them. `nkb_core::graphemes` counts these,
    /// and it is the only one of the four a tester can check by looking.
    pub graphemes: usize,
    pub code_points: usize,
    pub bytes: usize,
    /// Warnings the pack carried. It was still sent - warnings never block,
    /// only errors do - but a silent send would hide them.
    pub warnings: usize,
    /// The value as a person can see it: its text with invisible characters
    /// substituted, or - for a generated value - the recipe that makes it.
    /// `ux-spec.md` 2 requires this line and `nkb_core::preview` builds it.
    pub preview: ValuePreview,
    /// What the value is made of, as facts rather than as a sentence.
    pub shape: Vec<ShapeFact>,
}

impl ValueFacts {
    /// The facts about `value`, worked out the one way the palette and the
    /// project website both show them.
    ///
    /// `body` is what the value inserts on the day it went out, `literal` the
    /// text built from it and `metrics` its size measured from the recipe, all
    /// already in the caller's hands - a send has them before it touches the
    /// field, and building them twice would walk a value of a million
    /// characters twice.
    #[must_use]
    pub fn of(
        pack: &Pack,
        value: &PackValue,
        body: &ValueBody,
        literal: &str,
        metrics: TextMetrics,
        warnings: usize,
    ) -> Self {
        Self {
            reference: format!("{}/{}", pack.id, value.id),
            name: value.name.clone(),
            // Counted from the literal that went out, like the preview below and
            // for the same reason: the written form is escaped, so counting it
            // would answer a question nobody asked.
            graphemes: nkb_core::graphemes::count(literal),
            code_points: metrics.code_points,
            bytes: metrics.bytes,
            warnings,
            // Built from the RECIPE, not from the literal: a generated value is
            // shown as `255 × "a"`, and a written one as the text that went out
            // (never the escaped form, which `nkb emit` already answers for).
            // From the recipe also means a million-character value is not
            // walked end to end to show a hundred characters of it.
            preview: preview_of(body),
            shape: shape(literal),
        }
    }
}

/// What happened to one send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendOutcome {
    /// The value reached the field.
    Sent {
        facts: ValueFacts,
        /// What actually crossed the wire. Differs from `code_points` exactly
        /// when the value contains characters above the basic plane.
        utf16_units: usize,
        /// What became of the clearing before the value.
        clearing: ClearingOutcome,
        /// How far the route could follow the value after it left (`D95`,
        /// `D145`). When it could not follow the application, characters may be
        /// missing if it was busy, and when it handed the value to the input
        /// method, nothing says it reached a field. Both surfaces say so
        /// (`OBS-158`).
        following: Following,
        /// The system's text services that are on and could have changed the
        /// typed text on its way into the field (`D139`). Empty on a route that
        /// types nothing the system rewrites.
        may_alter: Substitutions,
    },
    /// Part of the value reached the field, and then delivery stopped. The
    /// field holds a fragment. The facts are those of the WHOLE value, because
    /// that is the value the fragment is a piece of, and the two numbers say
    /// how much of it crossed.
    ///
    /// Its own variant rather than [`SendOutcome::NotDelivered`] with a
    /// [`DeliveryError::Partial`] inside, because a caller must be able to say
    /// WHICH value was left half-written - the palette shows it and the command
    /// line names it (`OBS-126`). `NotDelivered` never carries `Partial` or `InFlight`.
    Interrupted {
        facts: ValueFacts,
        units_sent: usize,
        units_expected: usize,
        /// What became of the clearing before the value - the tester needs to
        /// know the field is empty-plus-fragment, not old-content-plus-fragment.
        clearing: ClearingOutcome,
        /// Why delivery stopped (`D95`).
        reason: StopReason,
    },
    /// Delivery stopped while keys were still on their way to the application
    /// (`D158`): `units_sent` arrived for certain, possibly none, and more of
    /// the value may still arrive. Apart from [`SendOutcome::Interrupted`],
    /// whose count is exact, because the field may end up holding more than the
    /// count, up to the whole value - and apart from
    /// [`SendOutcome::NotDelivered`], because something of THIS value may be in
    /// the field, so the palette and the block name it.
    InFlight {
        facts: ValueFacts,
        units_sent: usize,
        units_expected: usize,
        clearing: ClearingOutcome,
        reason: StopReason,
    },
    /// No pack of that name.
    NotFound,
    /// Present and with no text to send: it would not open, is not UTF-8 or
    /// is larger than a pack file may be - `reason` says which, so the
    /// sentence can (`OBS-247`).
    Unreadable { reason: SourceError },
    /// The pack has errors, so it is not loaded at all - pack-format.md 11.
    Refused { errors: usize },
    /// The pack loaded, but has no value at that position.
    NoSuchIndex { asked: usize, available: usize },
    /// The recipe describes more text than the format allows.
    ValueTooLarge { id: String, code: &'static str },
    /// There is no delivery route on this system.
    RouteUnavailable { reason: String },
    /// Clearing was asked for and did not go through. The value was NOT sent.
    /// Never [`KeystrokeError::FieldUnconfirmed`],
    /// [`KeystrokeError::InTerminal`] or
    /// [`KeystrokeError::ClosedToAccessibility`], [`KeystrokeError::FocusUnanswered`] or
    /// [`KeystrokeError::NoClearingKeys`]:
    /// those are skips, and the value goes on
    /// ([`ClearingOutcome::Skipped`]).
    NotCleared { error: KeystrokeError },
    /// There is a route, and none of the value arrived - refused before a key,
    /// or [`DeliveryError::NothingArrived`] after the keys stopped. A value that
    /// arrived in part is [`SendOutcome::Interrupted`].
    NotDelivered {
        error: DeliveryError,
        /// What became of the clearing when this happened - a cleared field
        /// with nothing sent is empty, not as the tester left it.
        clearing: ClearingOutcome,
    },
}

/// Sends one value, addressed by position within its pack or within the
/// values made for a limit.
///
/// # Positions start at one
///
/// `ux-spec.md` 4 shows the palette counting `7/34` to a person, and untouchable
/// rule 12 asks that a feature mean the same thing from both surfaces. A CLI
/// that started at zero would make `--index 7` and the counter's `7` two
/// different values, which is the kind of difference nobody notices until it has
/// produced a wrong bug report.
///
/// # Order is the pack's order
///
/// `D47`: the order of `[[values]]` is the order of testing and is untouchable.
/// So position 3 means the third value as the pack file writes it, not the third
/// alphabetically and not the third of some filtered view. For a limit it is
/// the third value as `nkb boundary` prints them.
#[must_use]
pub fn send_value(
    source: &dyn PackSource,
    format: &dyn PackFormat,
    delivery: &dyn ValueDelivery,
    keys: &dyn KeystrokeSender,
    request: &SendRequest<'_>,
    progress: &mut dyn FnMut(OnTheWay<'_>),
) -> SendOutcome {
    // Asked FIRST, before reading anything. A machine with no route should say
    // so rather than spend the work and fail at the last step - and on macOS
    // that is not hypothetical: OBS-70 measured that the system refuses the
    // call outright without a permission no script can grant.
    match delivery.availability() {
        Availability::Ready => {}
        Availability::Unavailable { reason } => return SendOutcome::RouteUnavailable { reason },
        // The route is there and the system will not use it for us until the
        // person allows it: the same refusal as a failed send, said before any
        // work is spent (`D138`).
        Availability::NeedsPermission => {
            return SendOutcome::NotDelivered {
                error: DeliveryError::NeedsPermission,
                clearing: ClearingOutcome::NotAsked,
            };
        }
    }

    let pack_id = match request.wanted {
        // Made from the limit, so nothing was read, and nothing carries a
        // warning.
        Wanted::Made(set) => {
            return deliver_one(set.pack(), delivery, keys, request, 0, progress);
        }
        Wanted::Pack(pack_id) => pack_id,
    };
    let text = match source.read(pack_id) {
        Ok(text) => text,
        Err(SourceError::NotFound) => return SendOutcome::NotFound,
        Err(reason @ (SourceError::Unreadable | SourceError::NotUtf8 | SourceError::TooLarge)) => {
            return SendOutcome::Unreadable { reason };
        }
    };

    // check first, refuse on any error, parse after - pack-format.md 11 and the
    // binding order in architektura.md 3, both of which live in `load_pack`.
    match crate::load_pack::load(format, pack_id, &text) {
        Ok(loaded) => deliver_one(
            &loaded.pack,
            delivery,
            keys,
            request,
            loaded.warnings,
            progress,
        ),
        Err(refused) => SendOutcome::Refused {
            errors: refused.errors,
        },
    }
}

fn deliver_one(
    pack: &Pack,
    delivery: &dyn ValueDelivery,
    keys: &dyn KeystrokeSender,
    request: &SendRequest<'_>,
    warnings: usize,
    progress: &mut dyn FnMut(OnTheWay<'_>),
) -> SendOutcome {
    let available = pack.values.len();
    let position = request.position;
    if position == 0 || position > available {
        return SendOutcome::NoSuchIndex {
            asked: position,
            available,
        };
    }
    // Checked immediately above, so this cannot wrap.
    let Some(value) = pack.values.get(position - 1) else {
        return SendOutcome::NoSuchIndex {
            asked: position,
            available,
        };
    };

    let chosen = Chosen {
        pack,
        value,
        warnings,
        on: request.on,
    };
    // `nkb send` has nobody to stop it from another thread: `Escape` is its stop.
    deliver_value(
        chosen,
        request.target,
        Means {
            delivery,
            keys,
            halt: &AtomicBool::new(false),
        },
        request.clearing,
        progress,
    )
}

/// A value on its way into the field, said while it goes (`OBS-160`): which
/// value, and how far it got. The facts are borrowed because they are counted
/// ONCE, at the first report, and the outcome at the end carries the same ones -
/// a million-character value is not walked twice.
#[derive(Debug, Clone, Copy)]
pub struct Sending<'a> {
    pub facts: &'a ValueFacts,
    pub progress: Progress,
}

/// What a send says on its way: the value going into the field, or what the
/// send stands on while nothing goes (`D145` point 76). One callback for both,
/// so a caller that wants only the value matches one arm and says nothing for
/// the other, and a route that has nothing to wait for never speaks the second.
#[derive(Debug, Clone, Copy)]
pub enum OnTheWay<'a> {
    /// The value is going in, and this is how far (`OBS-160`).
    Typing(Sending<'a>),
    /// The send waits for the person, before the first key (`D145` point 76).
    Waiting(Waiting),
}

/// Delivers one value that is ALREADY in memory, and reports what happened.
///
/// # Why this is public and separate from [`send_value`]
///
/// [`send_value`] reads the pack from a source every time it runs, which is
/// right for `nkb send`, a one-shot command. The palette's core loop is the
/// opposite: it loads a pack once and sends many values from it, because `W5`
/// (architektura.md 6a) requires the value shown to the tester to be the very
/// value that was sent - a re-read between the two could differ if the file
/// changed underneath. So `AdvanceSequence` holds the pack and calls THIS, which
/// takes the value it already has rather than an index to look up.
///
/// The clearing keys go out before the value. If clearing does not go through,
/// the value is not sent, and the outcome says which half happened. A focus
/// that could not be confirmed as a text field is not cleared at all, and the
/// value then goes uncleared ([`ClearingOutcome::Skipped`], `D76`). The returned
/// [`SendOutcome`] carries both the delivery result and the numbers the palette
/// shows, so one call answers both questions.
///
/// 🔴 `target` is read ONCE, by the caller, and both halves are aimed at it
/// (`D148`). Read again for each half, the clearing could be confirmed in one
/// window and pressed in another that came to the front during the wait for a
/// held modifier, and the value could follow the clearing into a third.
pub fn deliver_value(
    chosen: Chosen<'_>,
    target: TargetRef,
    means: Means<'_>,
    clearing: Clearing,
    progress: &mut dyn FnMut(OnTheWay<'_>),
) -> SendOutcome {
    let Chosen {
        pack,
        value,
        warnings,
        on,
    } = chosen;
    let Means {
        delivery,
        keys,
        halt,
    } = means;
    // The body for today: a `next-date` value becomes a date here and nowhere
    // earlier, so a palette left open for a week still types the right one.
    let body = value.definition.on(on);
    // Measured from the RECIPE, before anything is built - architektura.md 6.1.
    // A value declaring two billion characters is refused here without a single
    // byte being allocated for it - and, from today, without a single key
    // having been pressed in somebody else's field.
    let Some(metrics) = body.metrics() else {
        return SendOutcome::ValueTooLarge {
            id: value.id.clone(),
            code: ValueProblem::RepeatProductUnmeasurable.code(),
        };
    };

    let literal = match body.materialise() {
        Ok(text) => text,
        Err(problem) => {
            return SendOutcome::ValueTooLarge {
                id: value.id.clone(),
                code: problem.code(),
            };
        }
    };

    // The one door. Clearing that does not go through stops everything: the
    // value must not land on a field in an unknown state. A focus the door
    // could not confirm as a field is different - no key was pressed, the field
    // is as it was, and the value goes on top of it, said as such (`D76`).
    let clearing = match clearing {
        Clearing::Keep => ClearingOutcome::NotAsked,
        Clearing::Line => {
            match keys.send_keystrokes(&line_clearing_recipe(), target, halt, &mut |waiting| {
                progress(OnTheWay::Waiting(waiting));
            }) {
                Ok(()) => ClearingOutcome::Done,
                Err(KeystrokeError::FieldUnconfirmed) => {
                    ClearingOutcome::Skipped(SkipReason::Unconfirmed)
                }
                Err(KeystrokeError::InTerminal) => ClearingOutcome::Skipped(SkipReason::Terminal),
                Err(KeystrokeError::ClosedToAccessibility) => {
                    ClearingOutcome::Skipped(SkipReason::ClosedToAccessibility)
                }
                Err(KeystrokeError::FocusUnanswered) => {
                    ClearingOutcome::Skipped(SkipReason::Unanswered)
                }
                Err(KeystrokeError::NoClearingKeys) => {
                    ClearingOutcome::Skipped(SkipReason::NoClearingKeys)
                }
                Err(error) => return SendOutcome::NotCleared { error },
            }
        }
    };

    let expected_units = literal.encode_utf16().count();
    // Built only when something reached the field, so a refusal costs no
    // grapheme walk over a value that may be a million characters long.
    let facts = || ValueFacts::of(pack, value, &body, &literal, metrics, warnings);

    // Counted at the first report, if there is one, and kept for the outcome.
    let mut counted: Option<ValueFacts> = None;
    let delivered = delivery.deliver(&literal, target, halt, &mut |step| {
        progress(OnTheWay::Typing(Sending {
            facts: counted.get_or_insert_with(&facts),
            progress: step,
        }));
    });
    let mut facts = || counted.take().unwrap_or_else(&facts);

    match delivered {
        Ok(delivered) => SendOutcome::Sent {
            facts: facts(),
            utf16_units: delivered.utf16_units,
            clearing,
            following: delivered.following,
            may_alter: delivery.may_alter(&literal),
        },
        Err(DeliveryError::Partial {
            units_sent, reason, ..
        }) => SendOutcome::Interrupted {
            facts: facts(),
            units_sent,
            // The count this layer knows, so the two halves of the bad news
            // come from the same place and cannot disagree.
            units_expected: expected_units,
            clearing,
            reason,
        },
        Err(DeliveryError::InFlight {
            units_sent, reason, ..
        }) => SendOutcome::InFlight {
            facts: facts(),
            units_sent,
            units_expected: expected_units,
            clearing,
            reason,
        },
        Err(error) => SendOutcome::NotDelivered { error, clearing },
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
    use crate::ports::{
        Date, Delivered, Following, TargetRef, TranslationCheck, TranslationTarget,
    };
    use crate::test_support::FakeBoundaryText;
    use nkb_core::boundary::{self, FieldRule, Limit, Unit};
    use nkb_core::keys::KeyChord;
    use nkb_core::lint::{LintProblem, RuleCode};
    use nkb_core::pack::Risk;
    use nkb_core::text::LiteralText;
    use nkb_core::value::ValueBody;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// One log shared by both spies, so a test can assert the ORDER in which
    /// keys and text went out - which is the property that matters here.
    type Log = Rc<RefCell<Vec<String>>>;

    /// Records what it was handed, and can be told how to answer.
    struct Spy {
        available: Availability,
        fail_with: Option<DeliveryError>,
        log: Log,
    }

    impl Spy {
        fn ready(log: &Log) -> Self {
            Self {
                available: Availability::Ready,
                fail_with: None,
                log: Rc::clone(log),
            }
        }
    }

    impl ValueDelivery for Spy {
        fn availability(&self) -> Availability {
            self.available.clone()
        }
        fn target(&self) -> Option<TargetRef> {
            Some(TargetRef(1))
        }
        fn deliver(
            &self,
            text: &str,
            _target: TargetRef,
            _halt: &AtomicBool,
            _progress: &mut dyn FnMut(Progress),
        ) -> Result<Delivered, DeliveryError> {
            self.log.borrow_mut().push(format!("text:{text}"));
            match &self.fail_with {
                None => Ok(Delivered {
                    utf16_units: text.encode_utf16().count(),
                    following: Following::Application,
                }),
                Some(error) => Err(error.clone()),
            }
        }
    }

    struct KeySpy {
        fail_with: Option<KeystrokeError>,
        /// What the press says it waits for before its first key.
        says: Vec<Waiting>,
        log: Log,
    }

    impl KeySpy {
        fn working(log: &Log) -> Self {
            Self {
                fail_with: None,
                says: Vec::new(),
                log: Rc::clone(log),
            }
        }
    }

    impl KeystrokeSender for KeySpy {
        fn send_keystrokes(
            &self,
            chords: &[KeyChord],
            _target: TargetRef,
            _halt: &AtomicBool,
            waiting: &mut dyn FnMut(Waiting),
        ) -> Result<(), KeystrokeError> {
            for said in &self.says {
                self.log.borrow_mut().push(format!("says:{said:?}"));
                waiting(*said);
            }
            let described: Vec<String> = chords
                .iter()
                .map(|chord| format!("{}{:?}", if chord.shift { "Shift+" } else { "" }, chord.key))
                .collect();
            self.log
                .borrow_mut()
                .push(format!("keys:{}", described.join(",")));
            match &self.fail_with {
                None => Ok(()),
                Some(error) => Err(error.clone()),
            }
        }
    }

    struct Shelf;

    impl PackSource for Shelf {
        fn read(&self, _id: &str) -> Result<String, SourceError> {
            Ok("whatever, the format is scripted".to_owned())
        }
    }

    fn value(id: &str, text: &str) -> PackValue {
        PackValue {
            id: id.to_owned(),
            name: format!("Value {id}"),
            definition: ValueBody::Literal(LiteralText::new(text.to_owned())).into(),
            breaks: Some("It breaks something worth a whole sentence about it.".to_owned()),
            expect: None,
            risk: None,
            fields: Vec::new(),
            tags: Vec::new(),
            source: None,
            since: Some("1.0".to_owned()),
            shape: None,
            deprecated: false,
            replaced_by: None,
        }
    }

    fn a_pack(values: Vec<PackValue>) -> Pack {
        Pack {
            id: "sample".to_owned(),
            name: "Sample".to_owned(),
            description: "A pack for the tests in this module.".to_owned(),
            version: "1.0".to_owned(),
            updated: "2026-09-08".to_owned(),
            license: "CC-BY-4.0".to_owned(),
            authors: vec!["Naughty Keyboard".to_owned()],
            language: "en".to_owned(),
            risk: Risk::Normal,
            tags: Vec::new(),
            fields: vec!["any".to_owned()],
            source: None,
            values,
            pairs: Vec::new(),
        }
    }

    struct Scripted {
        errors: usize,
        pack: Option<Pack>,
    }

    impl Scripted {
        /// Two values: an ordinary one, and one carrying a character above the
        /// basic plane - the case the whole UTF-16 count exists for.
        fn two() -> Self {
            Self {
                errors: 0,
                pack: Some(a_pack(vec![
                    value("first", "ab"),
                    value("second", "a\u{1F600}"),
                ])),
            }
        }
    }

    impl PackFormat for Scripted {
        fn check(&self, _text: &str, _expected_id: &str) -> Vec<LintProblem> {
            (0..self.errors)
                .map(|_| LintProblem::new(RuleCode::PackWithoutValues))
                .collect()
        }
        fn parse(&self, _text: &str) -> Option<Pack> {
            self.pack.clone()
        }
        fn skeleton(&self, _id: &str, _today: Date) -> String {
            String::new()
        }
        fn canonical(&self, _text: &str) -> Option<String> {
            None
        }
        fn translated_pack(&self, _text: &str) -> TranslationTarget {
            TranslationTarget::NotATranslation
        }
        fn check_translation(&self, _t: &str, _o: &str) -> TranslationCheck {
            TranslationCheck::Compared(Vec::new())
        }
        fn same_insertions(&self, _before: &str, _after: &str) -> bool {
            true
        }
    }

    fn request(position: usize, clearing: Clearing) -> SendRequest<'static> {
        SendRequest {
            wanted: Wanted::Pack("sample"),
            position,
            clearing,
            on: crate::test_support::WRITTEN_ON,
            target: TargetRef(1),
        }
    }

    fn log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    #[test]
    fn positions_start_at_one_because_the_palette_counts_from_one() {
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Keep),
            &mut |_| {},
        );
        assert!(
            matches!(outcome, SendOutcome::Sent { .. }),
            "position 1 must be the first value, got {outcome:?}"
        );
        assert_eq!(log.borrow().as_slice(), ["text:ab"]);
    }

    #[test]
    fn keeping_the_field_presses_no_key_at_all() {
        // The negative promise in its plainest form: without clearing, the
        // only thing that goes out is the value's own characters.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Keep),
            &mut |_| {},
        );
        let SendOutcome::Sent { clearing, .. } = outcome else {
            panic!("expected a send, got {outcome:?}");
        };
        assert_eq!(clearing, ClearingOutcome::NotAsked);
        assert!(
            log.borrow().iter().all(|entry| entry.starts_with("text:")),
            "no keys may be pressed when the field is kept, got {:?}",
            log.borrow()
        );
    }

    #[test]
    fn clearing_presses_the_line_recipe_before_the_value_and_nothing_else() {
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        let SendOutcome::Sent { clearing, .. } = outcome else {
            panic!("expected a send, got {outcome:?}");
        };
        assert_eq!(clearing, ClearingOutcome::Done);
        // Order is the property: keys first, exactly the recipe, then the text.
        assert_eq!(
            log.borrow().as_slice(),
            ["keys:Home,Shift+End,Delete", "text:ab"]
        );
    }

    #[test]
    fn an_unconfirmed_field_gets_the_value_uncleared_and_the_outcome_says_so() {
        // `D76`: the door pressed nothing, because the focus could not be
        // confirmed as a text field. The field is as it was, so the value goes
        // on top of it - unlike a clearing that went part of the way.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy {
            fail_with: Some(KeystrokeError::FieldUnconfirmed),
            says: Vec::new(),
            log: Rc::clone(&log),
        };
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        let SendOutcome::Sent { clearing, .. } = outcome else {
            panic!("an unconfirmed field is a skip, not a refusal, got {outcome:?}");
        };
        assert_eq!(clearing, ClearingOutcome::Skipped(SkipReason::Unconfirmed));
        // The spy logs the request it then refuses, so the recipe appears once,
        // and the value follows it - the door, not this layer, pressed nothing.
        assert_eq!(
            log.borrow().as_slice(),
            ["keys:Home,Shift+End,Delete", "text:ab"]
        );
    }

    #[test]
    fn a_terminal_gets_the_value_uncleared_and_the_outcome_names_the_terminal() {
        // `OBS-141`: the door pressed nothing, because what the clearing keys do
        // in a terminal is the choice of the program running in it. The value
        // goes, and the reason is the terminal, not an unconfirmed field - the
        // tester is told a different sentence for each.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy {
            fail_with: Some(KeystrokeError::InTerminal),
            says: Vec::new(),
            log: Rc::clone(&log),
        };
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        let SendOutcome::Sent { clearing, .. } = outcome else {
            panic!("a terminal is a skip, not a refusal, got {outcome:?}");
        };
        assert_eq!(clearing, ClearingOutcome::Skipped(SkipReason::Terminal));
        assert_eq!(
            log.borrow().as_slice(),
            ["keys:Home,Shift+End,Delete", "text:ab"]
        );
    }

    #[test]
    fn a_window_closed_to_accessibility_gets_the_value_uncleared_and_the_outcome_names_it() {
        // `D125`: the door pressed nothing, because the window shows nothing
        // inside it. The value goes, and the reason is the window, so the
        // tester is told which setting causes it.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy {
            fail_with: Some(KeystrokeError::ClosedToAccessibility),
            says: Vec::new(),
            log: Rc::clone(&log),
        };
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        let SendOutcome::Sent { clearing, .. } = outcome else {
            panic!("a window closed to accessibility is a skip, not a refusal, got {outcome:?}");
        };
        assert_eq!(
            clearing,
            ClearingOutcome::Skipped(SkipReason::ClosedToAccessibility)
        );
        assert_eq!(
            log.borrow().as_slice(),
            ["keys:Home,Shift+End,Delete", "text:ab"]
        );
    }

    #[test]
    fn a_focus_not_identified_in_time_gets_the_value_uncleared_and_the_outcome_names_it() {
        // `OBS-258`: the door pressed nothing, because the application did not
        // answer in time. The value goes, and the reason is the time, so the
        // tester is told that rather than that the focus is no field.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy {
            fail_with: Some(KeystrokeError::FocusUnanswered),
            says: Vec::new(),
            log: Rc::clone(&log),
        };
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        let SendOutcome::Sent { clearing, .. } = outcome else {
            panic!("a focus not identified in time is a skip, not a refusal, got {outcome:?}");
        };
        assert_eq!(clearing, ClearingOutcome::Skipped(SkipReason::Unanswered));
        assert_eq!(
            log.borrow().as_slice(),
            ["keys:Home,Shift+End,Delete", "text:ab"]
        );
    }

    #[test]
    fn a_system_that_cannot_press_the_clearing_keys_gets_the_value_uncleared_and_the_outcome_names_it()
     {
        // The route types, and the clearing keys are another route that is not there: no
        // key was pressed, the field is as it was, and the value goes on top of it.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy {
            fail_with: Some(KeystrokeError::NoClearingKeys),
            says: Vec::new(),
            log: Rc::clone(&log),
        };
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        let SendOutcome::Sent { clearing, .. } = outcome else {
            panic!("a system without the clearing keys is a skip, not a refusal, got {outcome:?}");
        };
        assert_eq!(
            clearing,
            ClearingOutcome::Skipped(SkipReason::NoClearingKeys)
        );
    }

    #[test]
    fn a_held_modifier_refuses_the_clearing_and_the_value_stays_unsent() {
        // A half-cleared field with a whole value on top is the worst of both
        // outcomes, so a refused clearing stops everything and says which half.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy {
            fail_with: Some(KeystrokeError::ModifierHeld {
                which: "Ctrl".to_owned(),
            }),
            says: Vec::new(),
            log: Rc::clone(&log),
        };
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        assert_eq!(
            outcome,
            SendOutcome::NotCleared {
                error: KeystrokeError::ModifierHeld {
                    which: "Ctrl".to_owned()
                }
            }
        );
        assert!(
            !log.borrow().iter().any(|entry| entry.starts_with("text:")),
            "the value must not be sent after a refused clearing, got {:?}",
            log.borrow()
        );
    }

    #[test]
    fn a_value_the_format_refuses_touches_the_field_not_at_all() {
        // E026 refuses before allocation - and now before any key: a refused
        // value must leave the field exactly as it was, cleared or not.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let bomb = Scripted {
            errors: 0,
            pack: Some(a_pack(vec![PackValue {
                definition: ValueBody::Repeat {
                    unit: LiteralText::new("ab".to_owned()),
                    count: 2_000_000,
                }
                .into(),
                ..value("bomb", "")
            }])),
        };
        let outcome = send_value(
            &Shelf,
            &bomb,
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        assert!(
            matches!(outcome, SendOutcome::ValueTooLarge { .. }),
            "expected a refusal, got {outcome:?}"
        );
        assert!(
            log.borrow().is_empty(),
            "a refused value must press no key and send no text, got {:?}",
            log.borrow()
        );
    }

    #[test]
    fn position_zero_is_refused_rather_than_treated_as_the_first() {
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(0, Clearing::Line),
            &mut |_| {},
        );
        assert_eq!(
            outcome,
            SendOutcome::NoSuchIndex {
                asked: 0,
                available: 2
            }
        );
        assert!(
            log.borrow().is_empty(),
            "nothing may be pressed or delivered for a position that does not exist"
        );
    }

    #[test]
    fn a_position_past_the_end_says_how_many_there_are() {
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(9, Clearing::Keep),
            &mut |_| {},
        );
        assert_eq!(
            outcome,
            SendOutcome::NoSuchIndex {
                asked: 9,
                available: 2
            }
        );
    }

    #[test]
    fn an_astral_value_reports_more_units_than_code_points() {
        // The whole reason the port counts UTF-16 units rather than characters.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(2, Clearing::Keep),
            &mut |_| {},
        );
        let SendOutcome::Sent {
            facts: ValueFacts { code_points, .. },
            utf16_units,
            ..
        } = outcome
        else {
            panic!("expected a send, got {outcome:?}");
        };
        assert_eq!(code_points, 2, "'a' plus one emoji is two code points");
        assert_eq!(utf16_units, 3, "the emoji crosses as a surrogate pair");
    }

    #[test]
    fn a_generated_value_goes_out_whole_and_previews_as_its_recipe() {
        // The two halves of one send must not be confused: the FIELD gets all
        // two hundred and fifty-five characters, the PALETTE gets the recipe.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let generated = Scripted {
            errors: 0,
            pack: Some(a_pack(vec![PackValue {
                definition: ValueBody::Repeat {
                    unit: LiteralText::new("a".to_owned()),
                    count: 255,
                }
                .into(),
                ..value("len-255", "")
            }])),
        };
        let outcome = send_value(
            &Shelf,
            &generated,
            &spy,
            &keys,
            &request(1, Clearing::Keep),
            &mut |_| {},
        );
        let SendOutcome::Sent {
            facts:
                ValueFacts {
                    preview,
                    code_points,
                    ..
                },
            ..
        } = outcome
        else {
            panic!("expected a send, got {outcome:?}");
        };
        assert_eq!(code_points, 255);
        assert_eq!(
            preview,
            ValuePreview::Recipe(nkb_core::preview::Recipe {
                unit: "a".to_owned(),
                count: 255,
            })
        );
        // Equality, not `contains`: two hundred and fifty-six characters
        // contain two hundred and fifty-five, and the difference is the test.
        let sent = format!("text:{}", "a".repeat(255));
        assert_eq!(
            log.borrow().as_slice(),
            [sent].as_slice(),
            "the field must receive the whole value and nothing else"
        );
    }

    #[test]
    fn a_value_made_for_a_limit_reads_no_pack_and_goes_by_its_place_in_the_set() {
        // `D178`: the set the palette walks, typed by position as `nkb boundary`
        // prints it. Nothing is read, so a source that would panic is never asked.
        struct Untouched;
        impl PackSource for Untouched {
            fn read(&self, _id: &str) -> Result<String, SourceError> {
                panic!("a made set reads no pack");
            }
        }
        let rule = FieldRule::Length(Limit::new(Unit::Bytes, None, Some(4)).expect("in range"));
        let set = MadeSet::new(rule, &FakeBoundaryText);
        let values = boundary::values(rule);
        let made = |position| SendRequest {
            wanted: Wanted::Made(&set),
            ..request(position, Clearing::Keep)
        };
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        for (position, value) in (1..).zip(&values) {
            let outcome = send_value(
                &Untouched,
                &Scripted::two(),
                &spy,
                &keys,
                &made(position),
                &mut |_| {},
            );
            let SendOutcome::Sent { facts, .. } = outcome else {
                panic!("value {position} of the set goes, got {outcome:?}");
            };
            assert_eq!(facts.reference, format!("boundary/{}", value.id()));
            assert_eq!(facts.name, format!("name of {}", value.id()));
            assert_eq!(facts.warnings, 0);
            assert_eq!(
                log.borrow().last().map(String::as_str),
                Some(format!("text:{}", value.materialise()).as_str())
            );
        }
        let past = values.len() + 1;
        assert_eq!(
            send_value(
                &Untouched,
                &Scripted::two(),
                &spy,
                &keys,
                &made(past),
                &mut |_| {},
            ),
            SendOutcome::NoSuchIndex {
                asked: past,
                available: values.len()
            }
        );
    }

    #[test]
    fn a_machine_without_a_route_is_told_before_the_pack_is_even_read() {
        struct Exploding;
        impl PackSource for Exploding {
            fn read(&self, _id: &str) -> Result<String, SourceError> {
                panic!("the pack must not be read when there is no route to deliver it");
            }
        }
        let log = log();
        let spy = Spy {
            available: Availability::Unavailable {
                reason: "macOS".to_owned(),
            },
            fail_with: None,
            log: Rc::clone(&log),
        };
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Exploding,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        assert_eq!(
            outcome,
            SendOutcome::RouteUnavailable {
                reason: "macOS".to_owned()
            }
        );
        assert!(log.borrow().is_empty(), "no route means no key and no text");
    }

    #[test]
    fn a_route_the_system_holds_shut_refuses_before_any_work_and_names_the_permission() {
        // `D138`: asked first, like a missing route, but the person can change
        // this one, so it is a refusal of the send and not "no route".
        struct Exploding;
        impl PackSource for Exploding {
            fn read(&self, _id: &str) -> Result<String, SourceError> {
                panic!("the pack must not be read when the system holds the route shut");
            }
        }
        let log = log();
        let spy = Spy {
            available: Availability::NeedsPermission,
            fail_with: None,
            log: Rc::clone(&log),
        };
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Exploding,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        assert_eq!(
            outcome,
            SendOutcome::NotDelivered {
                error: DeliveryError::NeedsPermission,
                clearing: ClearingOutcome::NotAsked,
            }
        );
        assert!(
            log.borrow().is_empty(),
            "no permission means no key and no text"
        );
    }

    #[test]
    fn a_pack_with_errors_is_not_loaded_at_all_and_nothing_is_sent() {
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let broken = Scripted {
            errors: 2,
            pack: Some(a_pack(vec![value("first", "ab")])),
        };
        let outcome = send_value(
            &Shelf,
            &broken,
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |_| {},
        );
        assert_eq!(outcome, SendOutcome::Refused { errors: 2 });
        assert!(
            log.borrow().is_empty(),
            "pack-format.md 11 loads a pack whole or not at all - a refused pack sends nothing"
        );
    }

    #[test]
    fn a_partial_delivery_is_interrupted_names_its_value_and_says_whether_the_field_was_cleared() {
        let log = log();
        let spy = Spy {
            available: Availability::Ready,
            // The expected count is deliberately wrong here: this layer fills it
            // in, so both halves of the bad news come from one place.
            fail_with: Some(DeliveryError::Partial {
                units_sent: 1,
                units_expected: 0,
                reason: StopReason::FocusMoved,
            }),
            log: Rc::clone(&log),
        };
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(2, Clearing::Line),
            &mut |_| {},
        );
        // Never `Sent` - a fragment must not look like a value that arrived -
        // and never a bare `NotDelivered`, which could not say WHICH value was
        // left half-written (`OBS-126`).
        let SendOutcome::Interrupted {
            facts,
            units_sent,
            units_expected,
            clearing,
            reason,
        } = outcome
        else {
            panic!("a partial delivery must be an interruption, got {outcome:?}");
        };
        assert_eq!((units_sent, units_expected), (1, 3));
        assert_eq!(
            reason,
            StopReason::FocusMoved,
            "the route's reason travels up"
        );
        assert_eq!(facts.reference, "sample/second");
        assert_eq!(facts.name, "Value second");
        assert_eq!(
            (facts.code_points, facts.graphemes),
            (2, 2),
            "the facts are those of the whole value the fragment is a piece of"
        );
        assert_eq!(
            clearing,
            ClearingOutcome::Done,
            "the tester must learn the field is empty-plus-fragment, not old-plus-fragment"
        );
    }

    #[test]
    fn keys_on_their_way_name_their_value_even_with_none_known_to_have_arrived() {
        // `D158`: zero here is a floor, so unlike `NothingArrived` the value is
        // named - something of it may be in the field by the time anyone looks.
        let log = log();
        let spy = Spy {
            available: Availability::Ready,
            fail_with: Some(DeliveryError::InFlight {
                units_sent: 0,
                units_expected: 0,
                reason: StopReason::NotTaking,
            }),
            log: Rc::clone(&log),
        };
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(2, Clearing::Line),
            &mut |_| {},
        );
        let SendOutcome::InFlight {
            facts,
            units_sent,
            units_expected,
            clearing,
            reason,
        } = outcome
        else {
            panic!("keys on their way must stay on their way, got {outcome:?}");
        };
        assert_eq!((units_sent, units_expected), (0, 3), "this layer's count");
        assert_eq!(reason, StopReason::NotTaking);
        assert_eq!(facts.reference, "sample/second");
        assert_eq!(clearing, ClearingOutcome::Done);
    }

    #[test]
    fn nothing_arrived_is_not_a_fragment_and_keeps_what_the_clearing_did() {
        // `OBS-157`: zero units is not an interruption - there is no fragment
        // to name - and a field cleared first is empty, which the caller says.
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let spy = Spy {
            available: Availability::Ready,
            fail_with: Some(DeliveryError::NothingArrived {
                reason: StopReason::Dropped,
            }),
            log: Rc::clone(&log),
        };
        let keys = KeySpy::working(&log);
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(2, Clearing::Line),
            &mut |_| {},
        );
        assert_eq!(
            outcome,
            SendOutcome::NotDelivered {
                error: DeliveryError::NothingArrived {
                    reason: StopReason::Dropped
                },
                clearing: ClearingOutcome::Done,
            }
        );
    }

    #[test]
    fn a_delivery_that_could_not_follow_the_application_is_sent_and_says_so() {
        struct Unpaced;
        impl ValueDelivery for Unpaced {
            fn availability(&self) -> Availability {
                Availability::Ready
            }
            fn target(&self) -> Option<TargetRef> {
                Some(TargetRef(1))
            }
            fn deliver(
                &self,
                text: &str,
                _target: TargetRef,
                _halt: &AtomicBool,
                _progress: &mut dyn FnMut(Progress),
            ) -> Result<Delivered, DeliveryError> {
                Ok(Delivered {
                    utf16_units: text.encode_utf16().count(),
                    following: Following::System,
                })
            }
        }
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &Unpaced,
            &KeySpy::working(&log),
            &request(1, Clearing::Keep),
            &mut |_| {},
        );
        let SendOutcome::Sent { following, .. } = outcome else {
            panic!("an unpaced delivery still delivered, got {outcome:?}");
        };
        assert_eq!(
            following,
            Following::System,
            "the caller must learn it was not paced (`D95`)"
        );
    }

    #[test]
    fn a_value_on_its_way_is_told_with_the_facts_the_outcome_carries() {
        // `OBS-160`: what the palette draws while a value goes is the value that
        // goes - the same facts the outcome reports at the end, counted once.
        struct Reporting;
        impl ValueDelivery for Reporting {
            fn availability(&self) -> Availability {
                Availability::Ready
            }
            fn target(&self) -> Option<TargetRef> {
                Some(TargetRef(1))
            }
            fn deliver(
                &self,
                text: &str,
                _target: TargetRef,
                _halt: &AtomicBool,
                progress: &mut dyn FnMut(Progress),
            ) -> Result<Delivered, DeliveryError> {
                let total = text.encode_utf16().count();
                progress(Progress {
                    units_arrived: 1,
                    units_total: total,
                });
                progress(Progress {
                    units_arrived: total,
                    units_total: total,
                });
                Ok(Delivered {
                    utf16_units: total,
                    following: Following::Application,
                })
            }
        }
        let log = log();
        let keys = KeySpy::working(&log);
        let mut heard = Vec::new();
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &Reporting,
            &keys,
            &request(2, Clearing::Keep),
            &mut |way| {
                if let OnTheWay::Typing(sending) = way {
                    heard.push((sending.facts.clone(), sending.progress));
                }
            },
        );
        let SendOutcome::Sent { facts, .. } = outcome else {
            panic!("expected a send, got {outcome:?}");
        };
        assert_eq!(
            heard
                .iter()
                .map(|(_, step)| step.units_arrived)
                .collect::<Vec<_>>(),
            vec![1, 3],
            "every report reaches the caller, in order - `a` and an emoji are three units"
        );
        assert!(
            heard.iter().all(|(told, _)| *told == facts),
            "the value told on the way must be the value reported at the end"
        );
        assert_eq!(facts.reference, "sample/second");
    }

    #[test]
    fn a_wait_for_the_person_is_told_before_the_first_key_and_before_the_value() {
        // `D145` point 76: the window of the system stands before any key is pressed, and
        // the caller hears it and hears it end, in that order, ahead of the clearing and
        // the value.
        let log = log();
        let spy = Spy::ready(&log);
        let mut keys = KeySpy::working(&log);
        keys.says = vec![Waiting::Asking, Waiting::ForConsent, Waiting::Answered];
        let mut heard = Vec::new();
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Line),
            &mut |way| {
                if let OnTheWay::Waiting(waiting) = way {
                    heard.push(waiting);
                }
            },
        );
        assert!(matches!(outcome, SendOutcome::Sent { .. }), "{outcome:?}");
        assert_eq!(
            heard,
            [Waiting::Asking, Waiting::ForConsent, Waiting::Answered]
        );
        let log = log.borrow();
        assert_eq!(log[0], "says:Asking");
        assert_eq!(log[1], "says:ForConsent");
        assert_eq!(log[2], "says:Answered");
        assert!(log[3].starts_with("keys:"), "{log:?}");
        assert!(log[4].starts_with("text:"), "{log:?}");
    }

    #[test]
    fn a_send_that_presses_no_key_waits_for_no_one() {
        // At the cursor nothing is pressed but the value, so there is no window to wait for.
        let log = log();
        let spy = Spy::ready(&log);
        let mut keys = KeySpy::working(&log);
        keys.says = vec![Waiting::Asking, Waiting::ForConsent, Waiting::Answered];
        let mut heard = 0;
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Keep),
            &mut |way| {
                if matches!(way, OnTheWay::Waiting(_)) {
                    heard += 1;
                }
            },
        );
        assert!(matches!(outcome, SendOutcome::Sent { .. }), "{outcome:?}");
        assert_eq!(heard, 0);
    }

    #[test]
    fn a_route_with_nothing_to_say_on_the_way_tells_nothing() {
        // A short send and the clipboard report nothing, and nothing is made up
        // for them.
        let log = log();
        let spy = Spy::ready(&log);
        let keys = KeySpy::working(&log);
        let mut told = 0;
        let outcome = send_value(
            &Shelf,
            &Scripted::two(),
            &spy,
            &keys,
            &request(1, Clearing::Keep),
            &mut |_| told += 1,
        );
        assert!(matches!(outcome, SendOutcome::Sent { .. }), "{outcome:?}");
        assert_eq!(told, 0);
    }
}
