//! The words of the main window, put on it when it is made and again when the
//! language changes. The sentences are `nkb-adapters`'s, and a view writes none
//! of its own.

use nkb_adapters::i18n::{
    AboutLabel, FoldersLabel, GeneratorsLabel, HelpLabel, HelpPoint, MainLabel, SettingsLabel,
    ShortcutsLabel, StartLabel, ToolsLabel, ValuesLabel, about_label, box_placeholder,
    collapse_keys, connect_command, folders_label, generators_label, help_key, help_label,
    help_point, main_label, page_keys, search_keys, settings_label, shortcuts_label, start_label,
    tools_label, topic_words, values_label,
};
use nkb_adapters::settings_page::Topic;
use slint::{ComponentHandle, Global};

use crate::about::copyright;
use crate::look::{
    CommonWords, FoldersWords, GeneratorsWords, HelpWords, MainWindow, RailWords, SettingsWords,
    StartWords, ToolsWords, ValuesWords, Words,
};

/// Puts the words on the main window, with the title the system shows in the
/// taskbar and the task switcher.
pub fn say_in(window: &MainWindow) {
    window.set_window_title(main_label(MainLabel::Title).into());
    say(window);
}

/// Puts every word of the language in use on `window`.
pub fn say<W>(window: &W)
where
    W: ComponentHandle,
    for<'a> Words<'a>: Global<'a, W>,
{
    let words = window.global::<Words<'_>>();
    words.set_common(common());
    words.set_rail(rail());
    words.set_values(values());
    words.set_generators(generators());
    words.set_tools(tools());
    words.set_settings(settings());
    words.set_folders(folders());
    words.set_help(help());
    words.set_start(start());
}

fn common() -> CommonWords {
    let word = |label| main_label(label).into();
    CommonWords {
        in_use: word(MainLabel::InUse),
        next: word(MainLabel::Next),
        copy: word(MainLabel::Copy),
        search: word(MainLabel::Search),
        clear_search: word(MainLabel::ClearSearch),
        close_message: word(MainLabel::CloseMessage),
        nothing_found: word(MainLabel::NothingFound),
        nothing_found_about: word(MainLabel::NothingFoundAbout),
        search_keys: search_keys().into(),
    }
}

fn rail() -> RailWords {
    let word = |label| main_label(label).into();
    RailWords {
        small_window: word(MainLabel::SmallWindow),
        small_window_action: word(MainLabel::SmallWindowAction),
        values: word(MainLabel::Values),
        generators: word(MainLabel::Generators),
        tools: word(MainLabel::Tools),
        github: word(MainLabel::GitHub),
        github_action: word(MainLabel::GitHubAction),
        donate: word(MainLabel::Donate),
        donate_action: word(MainLabel::DonateAction),
        collapse: word(MainLabel::Collapse),
        expand: word(MainLabel::Expand),
        collapse_keys: collapse_keys().into(),
        help: word(MainLabel::Help),
        settings: word(MainLabel::Settings),
        page_keys: page_keys().into(),
    }
}

fn values() -> ValuesWords {
    let word = |label| values_label(label).into();
    ValuesWords {
        search: word(ValuesLabel::Search),
        all_packs: word(ValuesLabel::AllPacks),
        own_packs: word(ValuesLabel::OwnPacks),
        attack_text: word(ValuesLabel::AttackText),
        breaks: word(ValuesLabel::Breaks),
        expects: word(ValuesLabel::Expects),
        characters: word(ValuesLabel::Characters),
        code_points: word(ValuesLabel::CodePoints),
        bytes: word(ValuesLabel::Bytes),
        unseen_about: word(ValuesLabel::UnseenAbout),
        looks: word(ValuesLabel::Looks),
        type_next: word(ValuesLabel::TypeNext),
        type_next_keys: word(ValuesLabel::TypeNextKeys),
        is_next: word(ValuesLabel::IsNext),
        signs: word(ValuesLabel::Signs),
        sign: word(ValuesLabel::Sign),
        sign_code: word(ValuesLabel::SignCode),
        sign_name: word(ValuesLabel::SignName),
        invisible: word(ValuesLabel::Invisible),
    }
}

fn generators() -> GeneratorsWords {
    let word = |label| generators_label(label).into();
    GeneratorsWords {
        search: word(GeneratorsLabel::Search),
        all_generators: word(GeneratorsLabel::AllGenerators),
        type_these: word(GeneratorsLabel::TypeThese),
        type_these_keys: values_label(ValuesLabel::TypeNextKeys).into(),
        in_use_now: word(GeneratorsLabel::InUse),
        value: word(GeneratorsLabel::Value),
        rule_says: word(GeneratorsLabel::RuleSays),
    }
}

fn tools() -> ToolsWords {
    let word = |label| tools_label(label).into();
    ToolsWords {
        search: word(ToolsLabel::Search),
        all_tools: word(ToolsLabel::AllTools),
        hint: box_placeholder().into(),
        paste: word(ToolsLabel::Paste),
        paste_keys: word(ToolsLabel::KeyPaste),
        clear: word(ToolsLabel::Clear),
        units: word(ToolsLabel::Utf16Units),
        hard_to_see: word(ToolsLabel::HardToSee),
        normalization: word(ToolsLabel::Normalization),
        category: word(ToolsLabel::CategoryHead),
        bytes: word(ToolsLabel::ColumnUtf8),
    }
}

fn settings() -> SettingsWords {
    let word = |label| settings_label(label).into();
    let about = |label| about_label(label).into();
    SettingsWords {
        search: word(SettingsLabel::Search),
        all_settings: word(SettingsLabel::AllSettings),
        theme: word(SettingsLabel::Theme),
        text_size: word(SettingsLabel::TextSize),
        text_size_about: word(SettingsLabel::TextSizeAbout),
        window_size: word(SettingsLabel::WindowSize),
        window_size_about: word(SettingsLabel::WindowSizeAbout),
        language: topic_words(Topic::Language).0.into(),
        allow_assistants: word(SettingsLabel::AllowAssistants),
        off: word(SettingsLabel::Off),
        on: word(SettingsLabel::On),
        assistants_scope: word(SettingsLabel::AssistantsScope),
        connect: word(SettingsLabel::Connect),
        command: connect_command().into(),
        summary: about(AboutLabel::Summary),
        copyright: copyright().into(),
        warranty: about(AboutLabel::Warranty),
        licence: about(AboutLabel::LicenceText),
        file: word(SettingsLabel::File),
        open_file: word(SettingsLabel::OpenFile),
        open_file_action: word(SettingsLabel::OpenFileAction),
        press_keys: shortcuts_label(ShortcutsLabel::Press).into(),
        restore_shortcuts: shortcuts_label(ShortcutsLabel::RestoreAll).into(),
    }
}

fn folders() -> FoldersWords {
    let word = |label| folders_label(label).into();
    FoldersWords {
        intro: word(FoldersLabel::Intro),
        own: word(FoldersLabel::OwnHeading),
        own_about: word(FoldersLabel::OwnAbout),
        open_own: word(FoldersLabel::OpenOwnAction),
        team: word(FoldersLabel::TeamHeading),
        team_about: word(FoldersLabel::TeamAbout),
        open_team: word(FoldersLabel::OpenTeamAction),
        choose: word(FoldersLabel::Choose),
        choose_another: word(FoldersLabel::ChooseAnother),
        choose_team: word(FoldersLabel::ChooseAction),
        stop_using: word(FoldersLabel::StopUsing),
        stop_using_team: word(FoldersLabel::StopUsingAction),
        drop_hint: word(FoldersLabel::DropHint),
        drop_here: word(FoldersLabel::DropHere),
        how_to_write: help_label(HelpLabel::HowToWrite).into(),
    }
}

fn start() -> StartWords {
    let word = |label| start_label(label).into();
    StartWords {
        title: word(StartLabel::Title),
        about: word(StartLabel::About),
        click: help_point(HelpPoint::Click).0.into(),
        click_about: word(StartLabel::ClickAbout),
        press_about: help_point(HelpPoint::Press).1.into(),
        report: help_point(HelpPoint::Report).0.into(),
        report_about: word(StartLabel::ReportAbout),
        try_it: word(StartLabel::Try),
        box_name: word(StartLabel::BoxName),
        begin: word(StartLabel::Begin),
        browse: word(StartLabel::Browse),
        promise: word(StartLabel::Promise),
        allowed: help_label(HelpLabel::Allowed).into(),
    }
}

fn help() -> HelpWords {
    let word = |label| help_label(label).into();
    HelpWords {
        search: word(HelpLabel::Search),
        all_topics: word(HelpLabel::AllTopics),
        keys: help_key().into(),
        open_settings: word(HelpLabel::OpenSettings),
        read_more: word(HelpLabel::ReadMore),
        read_more_action: word(HelpLabel::ReadMoreAction),
    }
}
