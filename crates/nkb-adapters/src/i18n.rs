//! Every sentence the product says to a person, behind a key.
//!
//! Untouchable rule 9: user-visible text is never a literal at the place it is
//! shown - it is a translation key, and the keys are English too. This module is
//! the other end of that rule, and `architektura.md` 2.3 already names it: `i18n`
//! is an ADAPTER, present in both executables, sharing one MECHANISM while the
//! sets of keys differ.
//!
//! # The key is a Rust type path, not a second naming scheme
//!
//! `OBS-14` said `ux-spec.md` 6 carried no key column, so the keys would be
//! invented by whichever session implemented them first - differently each time.
//! The answer chosen is the cheapest one that cannot drift: THE KEY IS THE TYPE
//! PATH. `Message::EndOfPack` in the document is `Message::EndOfPack` here.
//! There is no table mapping document names to code names, because there is one
//! name.
//!
//! # Why a function per type instead of one enum of keys
//!
//! The tempting shape is a single `TextKey` enum covering everything. It was
//! rejected: it would DUPLICATE the variants of `Message`, `ChooseError` and the
//! rest, and the conversion into it can always be written with a `_ =>` arm - so
//! a new variant would compile, and would quietly render as somebody else's
//! sentence.
//!
//! Matching on the app's own types instead makes the COMPILER the completeness
//! guard: a new `Message` variant stops this module from building until a
//! sentence is written for it. That is stronger than any test, and it costs nothing.
//!
//! # Pattern and substitution are separate, and that is load-bearing
//!
//! Each `pattern_*` function is a pure table - key on the left, pattern on the
//! right, one per line - and the `*` functions substitute. The split keeps two
//! responsibilities apart, and it buys something specific: the table is exactly
//! what `tools/sprawdz-kontrakt.py` reads, comparing it to `ux-spec.md` 6 BYTE
//! FOR BYTE. Were the sentences assembled with `format!`, the bridge would have
//! to run the code or guess the arguments, and a bridge that guesses is a bridge
//! that goes green while the document drifts.
//!
//! So the patterns here carry `{name}` placeholders in the same places the
//! document does. That is why `fill` exists instead of `format!`: `format!`
//! needs its literal inline, which would put the sentence back at the call site.
//!
//! # The language is asked for in one place
//!
//! Each table is wrapped in `said!`, which gives the English sentence back in
//! the language spoken now ([`crate::language`], `D224`). So nothing at a call
//! site knows a language, a new one is a new file, and a sentence without a
//! translation is still a sentence.
//!
//! 🔴 A sentence built from pieces reads well in English only. A pattern is a
//! whole sentence, and what goes into its places is a name, a number or a text
//! somebody else wrote - never a word that another language would have to bend.
//! A count stands after its noun ("packs: {count}"), because the words for two
//! and for five differ in half of the languages.
//!
//! # What this module does NOT cover, said plainly
//!
//! The CLI still prints literals. The gap between untouchable rules 8 and 9 was
//! settled in `00-ODSTEPSTWA.md` - CLI messages go through keys too, with
//! exactly one value per key - and that move is a piece of work of its own, not
//! part of the palette. `OBS-14` carries it.

use nkb_core::hotkeys::{Bindings, HotkeyAction, HotkeyChord};

// A file for each subject: the words of one window, or one kind of sentence,
// and their tests. This file keeps only what several of them are built from.
// Nothing outside depends on the division: every name below is reached as
// `nkb_adapters::i18n::<name>`.
mod about;
pub mod browser;
mod catalogue;
mod causes;
mod environment;
mod faults;
mod fill;
mod folders;
mod foreign;
mod generator;
mod generators_page;
mod help;
mod main_window;
mod messages;
mod packs;
mod palette;
mod preview;
mod registration;
mod settings;
mod settings_page;
mod shortcuts;
mod start_page;
mod stop;
mod substitutions;
mod support;
mod system_reasons;
mod tools;
mod typing;

use crate::language::said;
pub use about::{AboutLabel, about_copyright, about_label};
pub use catalogue::{
    choose_error, folder_not_read, misnamed_note, pack_overrides, pack_source, packs_left_out,
    source_badge,
};
pub use causes::closed_window as closed_window_cause;
pub use environment::{Environment, OwnWindow, environment, nothing_sent_for};
pub use faults::{Startup, startup_failure, worker_stopped};
pub(crate) use fill::fill;
pub use folders::{
    FoldersLabel, file_manager_failed, folder_state, folder_window_failed, folders_label,
    own_folder_not_made, team_folder_kept, team_folder_refused,
};
pub use foreign::shown_path;
pub use generator::{
    GeneratorLabel, generator_count, generator_detail, generator_heading, generator_label,
    length_account, made_side, rule_side,
};
pub(crate) use generator::{
    generator_choices, generator_length, generator_lines, generator_problem,
};
pub use generators_page::{GeneratorsLabel, generator_finds, generators_label, made_order};
pub use help::{
    HelpLabel, HelpNote, HelpPoint, help_kept, help_key, help_label, help_note,
    help_opens_settings, help_point, help_press, help_report, help_topic_words,
};
pub use main_window::{
    MainLabel, ValuesLabel, collapse_keys, found_count, how_next, how_then, left_out, main_label,
    next_now, pack_not_loaded, page_keys, search_keys, values_count, values_label,
};
pub use messages::message;
pub use packs::{
    MatchPlace, PacksLabel, found_in, no_match, pack_problems, pack_refused, pack_unreadable,
    packs_label, packs_summary, packs_summary_filtered, pair_halves, recent_heading, value_aside,
    value_gone,
};
use palette::pattern_palette_label;
pub use palette::{
    PaletteLabel, back_action, back_to, browser_did_not_open, counter, counts, label,
    next_end_of_pack, next_value, no_value_yet, pair_half, previous_types, repeat_types, sent_to,
    skip_action, skip_to, typing_counter, warnings,
};
pub use preview::{
    not_guaranteed, padded_recipe, preview_elided, preview_line, recipe, shape_fact, shape_line,
};
pub use registration::{ended, entry_news, registration, registrations, shortcuts_unavailable};
pub use settings::{settings_file_fault, settings_message};
pub use settings_page::{
    SettingsLabel, assistants_not_saved, connect_command, language_not_saved, look_not_saved,
    settings_label, theme_name, theme_note, topic_words,
};
pub use shortcuts::{
    ShortcutsLabel, shortcut_answer, shortcut_change, shortcut_keep, shortcut_restore,
    shortcut_risk, shortcut_several_keys, shortcuts_label,
};
pub use start_page::{StartLabel, start_label};
pub use stop::stop_reason;
pub use substitutions::substitution_names;
pub use support::{SupportLabel, support_label};
pub use system_reasons::{focus_reason, menu_reason, spaces_reason, stacking_reason};
pub use tools::{
    PasteNote, ToolsLabel, bad_byte_name, box_placeholder, box_placeholder_on, broken_items,
    change_heading, compare_waiting, evened_line_ends, inspect_empty, lone_surrogate_name,
    normalization_line, paste_note, too_many_changes, tool_about, tool_words, tools_label,
    verdict_pill, verdict_sentence,
};

/// What one of the ten global actions is called, in the tester's words.
///
/// A component of a sentence rather than a sentence, so it returns a borrowed
/// string: it is substituted into `{action}`, and allocating ten times per press
/// to hand a name to `fill` would be waste for nothing.
///
/// `ToggleVisibility` is "collapse or expand", never "show or hide", because the
/// small window never hides - `hide()` destroys the window and loses
/// `WS_EX_NOACTIVATE` (`OBS-80`). A name promising a behaviour the product does
/// not have is a defect in the name.
#[must_use]
pub fn action_name(action: HotkeyAction) -> &'static str {
    said!(match action {
        // A verb, because the press TYPES the value: "Next value" alone reads as
        // moving on (`D120`).
        HotkeyAction::NextValue => "Type the next value",
        HotkeyAction::PreviousValue => "Go back one value and type it",
        HotkeyAction::RepeatLast => "Type the same value again",
        HotkeyAction::RestartPack => "Start the pack again",
        HotkeyAction::CopyReport => "Copy a report of the last value",
        HotkeyAction::MarkOk => "Mark as working",
        HotkeyAction::MarkProblem => "Mark as a problem",
        HotkeyAction::MarkSuspect => "Mark as suspect",
        HotkeyAction::OpenPacks => "Find a value",
        HotkeyAction::ToggleVisibility => "Collapse or expand the small window",
        HotkeyAction::SkipValue => "Skip a value",
        HotkeyAction::BackOneValue => "Go back one value",
        HotkeyAction::NextPack => "Next pack",
        HotkeyAction::PreviousPack => "Previous pack",
    })
}

/// A shortcut written the way a tester reads it: `Alt+Shift+N`.
///
/// The words are the core's ([`HotkeyChord::text`]), the same text the settings
/// file holds, so a shortcut on the screen is exactly what the tester writes
/// to change it. Keyboards print these words untranslated, which is why no
/// language has its own entry here. `Space` is a word rather than a character
/// on purpose - a blank between two plus signs is not readable as a key.
///
/// The words are those of the system the build runs on: Option and Command on
/// macOS, where the tester calls the keys so (`OBS-115`, which had no victim until
/// the palette ran there). Both ways are read back by the parser.
#[must_use]
pub fn chord(chord: HotkeyChord) -> String {
    chord.display(crate::shortcuts::CONVENTION)
}

/// The shortcut an action answers to in this run, as text.
///
/// Reads the bindings IN EFFECT - the defaults with the tester's own on top
/// (`K4`) - which every caller passes in. This is the one function every
/// sentence naming a shortcut goes through, so a shortcut changed in the
/// settings file is changed in every sentence at once.
fn chord_text(bindings: &Bindings, action: HotkeyAction) -> String {
    chord(bindings.chord(action))
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::shortcuts::{CONVENTION, default_bindings as defaults};
    use nkb_app::advance_sequence::Message;
    use nkb_app::ports::ShortcutRegistration;
    use nkb_core::hotkeys::{Convention, HotkeyKey};

    /// Every sentence that has a rule to keep. Each file lists its own, beside
    /// the tests of its words.
    fn every_sentence() -> Vec<String> {
        [
            messages::tests::every_sentence(),
            catalogue::tests::every_sentence(),
            registration::tests::every_sentence(),
            faults::tests::every_sentence(),
            settings::tests::every_sentence(),
            packs::tests::every_sentence(),
        ]
        .concat()
    }

    #[test]
    fn no_sentence_leaves_a_placeholder_standing() {
        // The one failure `fill` cannot prevent on its own: a pattern naming an
        // argument the caller does not pass. It would reach a tester as a raw
        // `{sent}` in the palette.
        for sentence in every_sentence() {
            assert!(
                !sentence.contains('{') && !sentence.contains('}'),
                "a placeholder was left unfilled: {sentence}"
            );
        }
    }

    #[test]
    fn no_sentence_hands_nkb_lint_a_pack_identifier() {
        // `OBS-235`: `nkb lint` reads exactly the file it is named, so an
        // identifier after it is a usage error. These are the two identifiers
        // `every_sentence` fills in.
        for sentence in every_sentence() {
            for id in ["unicode-text", "locale-cz"] {
                assert!(
                    !sentence.contains(&format!("nkb lint {id}")),
                    "a sentence sends the tester to a usage error: {sentence}"
                );
            }
        }
    }

    #[test]
    fn every_sentence_obeys_the_rules_the_document_sets_for_them() {
        for sentence in every_sentence() {
            assert!(!sentence.is_empty(), "a key with no sentence");
            // Untouchable rule 13: these strings live in the product repository.
            assert!(
                !sentence.contains('\u{2014}') && !sentence.contains('\u{2013}'),
                "long dash in a product string: {sentence}"
            );
            // The macOS modifier glyphs the document used to carry. On Windows
            // they name keys the tester does not have.
            assert!(
                !sentence.contains('\u{2303}') && !sentence.contains('\u{2325}'),
                "macOS modifier glyph in a sentence: {sentence}"
            );
            assert!(
                !sentence.to_lowercase().contains("sorry"),
                "an apology stands where an instruction belongs: {sentence}"
            );
            // "One to two sentences. A third means it belongs in help."
            // A stop is a stop only before a space: the full stops inside a file name
            // or a path end nothing.
            let stops = sentence
                .split_inclusive(". ")
                .flat_map(|part| part.split_inclusive("? "))
                .filter(|part| !part.trim().is_empty())
                .count();
            assert!(
                stops <= 2,
                "{stops} sentences, the document allows two: {sentence}"
            );
        }
    }

    #[test]
    fn every_action_has_a_name_and_a_readable_shortcut() {
        let mut names = Vec::new();
        for action in HotkeyAction::ALL {
            let name = action_name(action);
            assert!(!name.is_empty(), "{action:?} has no name");
            names.push(name);

            let text = chord_text(&defaults(), action);
            assert!(!text.is_empty(), "{action:?} has no shortcut text");
            match CONVENTION {
                Convention::Windows => assert!(
                    text.starts_with("Alt+Shift+"),
                    "{action:?} reads as {text}, and every default is Alt+Shift+<key> (D82)"
                ),
                Convention::Linux => assert!(
                    text.starts_with("Ctrl+Alt+"),
                    "{action:?} reads as {text}, and every default is Ctrl+Alt+<key> (D145)"
                ),
                Convention::MacOs => {}
            }
        }
        names.sort_unstable();
        let before = names.len();
        names.dedup();
        assert_eq!(
            before,
            names.len(),
            "two actions share a name, so a message naming one would be ambiguous"
        );
    }

    #[test]
    fn a_shortcut_reads_the_way_a_tester_writes_it() {
        let family = match CONVENTION {
            Convention::Windows => Some("Alt+Shift+"),
            Convention::Linux => Some("Ctrl+Alt+"),
            Convention::MacOs => None,
        };
        if let Some(family) = family {
            assert_eq!(
                chord_text(&defaults(), HotkeyAction::NextValue),
                format!("{family}N")
            );
            assert_eq!(
                chord_text(&defaults(), HotkeyAction::RestartPack),
                format!("{family}0")
            );
            assert_eq!(
                chord_text(&defaults(), HotkeyAction::OpenPacks),
                format!("{family}Space")
            );
        }
        assert_eq!(
            chord(HotkeyChord {
                ctrl: true,
                alt: true,
                shift: true,
                win: true,
                key: HotkeyKey::H,
            }),
            match CONVENTION {
                Convention::MacOs => "Control+Option+Shift+Command+H",
                Convention::Linux => "Ctrl+Alt+Shift+Super+H",
                Convention::Windows => "Ctrl+Alt+Shift+Win+H",
            }
        );
    }

    #[test]
    fn a_shortcut_set_in_the_settings_file_is_the_one_every_sentence_names() {
        let (mine, refused) = defaults().with(&[
            (
                HotkeyAction::RestartPack,
                HotkeyChord::parse("Ctrl+Alt+Win+9").expect("reads"),
            ),
            (
                HotkeyAction::OpenPacks,
                HotkeyChord::parse("Ctrl+Alt+Win+F7").expect("reads"),
            ),
        ]);
        assert!(refused.is_empty());
        // The words of the system the tests run on, as the screen says them.
        let (nine, f7) = (
            chord(mine.chord(HotkeyAction::RestartPack)),
            chord(mine.chord(HotkeyAction::OpenPacks)),
        );
        let out = message(&Message::CounterKept { done: 1, total: 2 }, &mine);
        assert!(out.contains(&nine), "{out}");
        // `UX-GUI-014`: no pack sends the tester to the shortcut that opens the main window.
        assert_eq!(
            message(&Message::NoPack, &mine),
            format!("No pack is chosen, so there is nothing to send. Press {f7} to choose one.")
        );
        let taken = registration(
            &ShortcutRegistration::Taken,
            HotkeyAction::RestartPack,
            mine.chord(HotkeyAction::RestartPack),
        )
        .expect("said");
        assert!(
            taken.starts_with(&format!("{nine} is already taken")),
            "{taken}"
        );
        assert!(
            !taken.contains("cannot change"),
            "the file can change it now: {taken}"
        );
    }
}
