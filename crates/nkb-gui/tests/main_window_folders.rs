//! The folders packs come from, in the main window (`D173`, `D175`), wired as
//! the program wires them, with no screen: what the buttons ask for, what a drop
//! does, and what the page says once the worker and the system have answered.
//!
//! What a folder says of itself is tested in `nkb-adapters` (`folders_page`), and
//! what makes a folder the team's in `live/folders.rs`.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod keyboard;
#[allow(dead_code)]
mod main_kit;
#[allow(dead_code)]
mod offscreen;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use keyboard::tap_key;
use main_kit::{Kit, kit_with, settle, wait_until};
use nkb_adapters::PackFolders;
use nkb_adapters::settings_page::Topic;
use nkb_adapters::system_folders::{PickError, Picked};
use nkb_app::SourceSkipped;
use nkb_gui::live::{Command, TeamChange, TeamFolderNews};
use nkb_gui::look::{MainWindow, Page, SaidKind, SettingsData, Topic as TopicShown};
use nkb_gui::main_window::{Open, Place};
use nkb_gui::on_request::{AtASend, InTheWay};
use slint::platform::Key;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::{ComponentHandle, Model};

const PACK: &str = r#"[pack]
schema = 1
id = "of-the-team"
name = "Of the team"
version = "1.0"
description = "What our team tests with."

[[values]]
id = "a-value"
name = "A value"
type = "text"
value = "a value"
breaks = "Nothing at all."
expect = "The value is kept."
"#;

/// A folder of the test's own, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir()
            .join("nkb-folders-page-tests")
            .join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a scratch folder");
        Self(path)
    }

    /// Where the own folder goes. Nobody has made it yet.
    fn own(&self) -> PathBuf {
        self.0.join("own")
    }

    fn folder(&self, name: &str) -> PathBuf {
        let folder = self.0.join(name);
        std::fs::create_dir_all(&folder).expect("a folder");
        folder
    }

    fn kit(&self, team: Option<&Path>) -> Kit {
        let team = team.map(Path::to_path_buf).ok_or(SourceSkipped::NotSet);
        kit_with(PackFolders::new(team, Ok(self.own())))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn data(window: &MainWindow) -> SettingsData<'_> {
    window.global::<SettingsData<'_>>()
}

/// The window on the folders, once they have been looked into.
fn opened(surface: &Rc<MinimalSoftwareWindow>, kit: &Kit) -> Rc<Open> {
    kit.main.open_at(Place::Setting(Topic::Packs));
    let open = kit.main.window().expect("the window is open");
    open.take_with(None);
    settle(surface);
    looked(&open);
    let _ = kit.keyboard.taken();
    open
}

/// Waits until the folders have been looked into again.
fn looked(open: &Rc<Open>) {
    wait_until(|| !open.is_reading());
}

fn asked_for(kit: &Kit) -> Option<PathBuf> {
    match kit.asked().as_slice() {
        [Command::TeamFolder(folder)] => folder.clone(),
        other => panic!("the worker was asked {other:?}"),
    }
}

fn kept(team: &Path) -> TeamFolderNews {
    TeamFolderNews {
        team: Some(team.to_path_buf()),
        change: TeamChange::Saved,
        said: String::from("The team folder is saved."),
    }
}

#[test]
fn the_values_lead_to_the_folders_and_the_own_one_is_made_when_it_is_opened() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("own");
    let kit = scratch.kit(None);
    let open = kit.opened();
    settle(&surface);
    open.view().invoke_add_own();
    settle(&surface);
    looked(&open);
    assert_eq!(open.view().get_page(), Page::Settings);
    let data = data(open.view());
    assert_eq!(data.get_topic(), TopicShown::Packs);
    let own = data.get_own_folder();
    assert_eq!(own.path, scratch.own().display().to_string());
    assert_eq!((own.open.as_str(), own.fault), ("Create and open", false));
    let team = data.get_team_folder();
    assert_eq!(team.state, "No folder chosen yet.");
    assert!(!team.chosen && !team.opens, "{team:?}");

    data.invoke_open_own_folder();
    assert!(scratch.own().is_dir(), "the click made no folder");
    assert_eq!(*kit.system.shown.borrow(), [scratch.own()]);
    looked(&open);
    let own = data.get_own_folder();
    assert_eq!(
        (own.open.as_str(), own.state.as_str()),
        ("Open", "packs: 0")
    );
}

/// Something else stands where the folder goes.
#[test]
fn an_own_folder_that_cannot_be_made_says_why() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("own-is-a-file");
    std::fs::write(scratch.own(), "not a folder").expect("a file");
    let kit = scratch.kit(None);
    let open = opened(&surface, &kit);
    assert!(data(open.view()).get_own_folder().fault);
    data(open.view()).invoke_open_own_folder();
    let said = open.view().get_said();
    assert!(
        said.starts_with("Your own folder could not be created:"),
        "{said}"
    );
    assert!(kit.system.shown.borrow().is_empty());
}

#[test]
fn a_chosen_folder_is_the_workers_to_take_and_its_packs_join_the_list() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("choose");
    let kit = scratch.kit(None);
    let open = opened(&surface, &kit);
    let page = data(open.view());

    page.invoke_choose_folder();
    assert_eq!(*kit.system.picks.borrow(), [None], "nothing to open it in");
    assert!(page.get_choosing());
    assert_eq!(
        open.view().get_said(),
        "Choose the folder in the window the system opened."
    );
    page.invoke_choose_folder();
    assert_eq!(
        kit.system.picks.borrow().len(),
        1,
        "a second window over it"
    );
    assert_eq!(
        kit.main.at_a_send(),
        AtASend::Choosing,
        "a value typed now would go into the window of the system"
    );

    let team = scratch.folder("team packs");
    std::fs::write(team.join("of-the-team.toml"), PACK).expect("a pack");
    kit.main.folder_chosen(Ok(Picked::Folder(team.clone())));
    assert!(!page.get_choosing());
    assert_eq!(open.view().get_said(), "", "the other window is gone");
    assert_eq!(asked_for(&kit), Some(team.clone()));

    kit.main.heard_of_folders(kept(&team));
    assert_eq!(open.view().get_said(), "The team folder is saved.");
    assert_eq!(open.view().get_said_kind(), SaidKind::Good);
    let shown = page.get_team_folder();
    assert_eq!(shown.path, team.display().to_string());
    assert_eq!(shown.state, "Reading the folder...");
    looked(&open);
    assert_eq!(page.get_team_folder().state, "packs: 1");
    open.view().invoke_turn_to(Page::Values);
    settle(&surface);
    let lines = open.view().get_lines();
    assert!(
        lines.iter().any(|line| line.name == "Packs of your team"),
        "the packs of the team are not in the list"
    );

    // The next window opens where the team's folder is.
    open.view().invoke_add_own();
    looked(&open);
    page.invoke_choose_folder();
    assert_eq!(kit.system.picks.borrow()[1], Some(team));
    kit.main.folder_chosen(Ok(Picked::Cancelled));
    assert!(!page.get_choosing());
    assert!(kit.asked().is_empty(), "a cancelled choice asked for one");
    page.invoke_stop_using_folder();
    assert_eq!(asked_for(&kit), None);
}

#[test]
fn a_desktop_with_no_window_for_folders_says_what_to_do_instead() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("no-window");
    let kit = scratch.kit(None);
    let open = opened(&surface, &kit);
    data(open.view()).invoke_choose_folder();
    kit.main.folder_chosen(Err(PickError::NoWindow));
    let said = open.view().get_said();
    assert!(said.contains("Drop the folder on this window"), "{said}");
    assert_eq!(open.view().get_said_kind(), SaidKind::Bad);
    assert!(!data(open.view()).get_choosing(), "no second try");
}

/// The answers come when they come: a window that is gone by then must not
/// swallow them.
#[test]
fn what_came_of_a_choice_is_said_by_the_small_window_when_this_one_is_gone() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("gone");
    let kit = scratch.kit(None);
    let open = opened(&surface, &kit);
    data(open.view()).invoke_choose_folder();
    open.close();
    assert_eq!(kit.main.at_a_send(), AtASend::Closed);
    let team = scratch.folder("team");
    kit.main.folder_chosen(Ok(Picked::Folder(team.clone())));
    assert_eq!(asked_for(&kit), Some(team.clone()));
    kit.main.heard_of_folders(kept(&team));
    assert_eq!(*kit.said.borrow(), ["The team folder is saved."]);

    let open = opened(&surface, &kit);
    let page = data(open.view());
    assert!(!page.get_choosing(), "it waits for a window of before");
    assert_eq!(page.get_team_folder().state, "packs: 0");
}

#[test]
fn a_refused_folder_leaves_the_one_before() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("refused");
    let team = scratch.folder("team");
    let kit = scratch.kit(Some(&team));
    let open = opened(&surface, &kit);
    kit.main.heard_of_folders(TeamFolderNews {
        team: Some(team.clone()),
        change: TeamChange::Refused,
        said: String::from("This is not a folder."),
    });
    assert_eq!(open.view().get_said_kind(), SaidKind::Bad);
    let shown = data(open.view()).get_team_folder();
    assert_eq!(shown.path, team.display().to_string());
    assert_eq!(shown.state, "packs: 0", "it is known already");

    // One in effect that was not saved is not all that was asked for.
    kit.main.heard_of_folders(TeamFolderNews {
        team: None,
        change: TeamChange::UntilClosed,
        said: String::from("It was not saved."),
    });
    assert_eq!(open.view().get_said_kind(), SaidKind::Warn);
    assert_eq!(data(open.view()).get_team_folder().path, "");
}

#[test]
fn the_first_thing_of_a_drop_is_the_folder_and_the_rest_are_named_with_the_answer() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("drop");
    let kit = scratch.kit(None);
    let open = opened(&surface, &kit);
    let page = data(open.view());

    open.dragged(true);
    assert!(
        page.get_dropping(),
        "the page does not say it can be dropped"
    );
    open.dragged(false);
    assert!(!page.get_dropping());
    open.dragged(true);
    for thing in ["first", "second", "third"] {
        open.dropped(scratch.0.join(thing));
    }
    assert!(!page.get_dropping());
    let asked = RefCell::new(Vec::new());
    wait_until(|| {
        asked.borrow_mut().extend(kit.asked());
        !asked.borrow().is_empty()
    });
    let first = scratch.0.join("first");
    let asked = asked.into_inner();
    assert!(
        matches!(asked.as_slice(), [Command::TeamFolder(Some(path))] if *path == first),
        "{asked:?}"
    );
    let refused = || TeamFolderNews {
        team: None,
        change: TeamChange::Refused,
        said: String::from("This is not a folder: first"),
    };
    kit.main.heard_of_folders(refused());
    assert_eq!(
        open.view().get_said(),
        "More than one thing was dropped. Only the first is used. This is not a folder: first"
    );
    // Said once.
    kit.main.heard_of_folders(refused());
    assert_eq!(open.view().get_said(), "This is not a folder: first");
}

/// A person who drops something on the values does not see the setting it would
/// change.
#[test]
fn a_drop_on_another_page_changes_nothing_and_says_where_to_drop() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("drop-elsewhere");
    let kit = scratch.kit(None);
    let open = kit.opened();
    settle(&surface);
    open.dropped(scratch.folder("team"));
    wait_until(|| open.view().get_said() != "");
    assert_eq!(
        open.view().get_said(),
        "What you dropped was not used. You can drop a folder with packs in Settings, under Your packs."
    );
    assert!(kit.asked().is_empty(), "it was used all the same");
    assert_eq!(open.view().get_page(), Page::Values);
}

/// The file manager is where packs are put into the folder, so the window looks
/// again when a person comes back from it.
#[test]
fn a_pack_put_there_meanwhile_is_there_when_a_person_comes_back() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("again");
    let team = scratch.folder("team");
    let kit = scratch.kit(Some(&team));
    let open = opened(&surface, &kit);
    let state = || data(open.view()).get_team_folder().state;
    assert_eq!(state(), "packs: 0");
    open.left();
    std::fs::write(team.join("of-the-team.toml"), PACK).expect("a pack");
    std::fs::write(team.join("Not A Pack.toml"), "").expect("a file");
    open.entered();
    assert_eq!(state(), "packs: 0", "what is known stands while it looks");
    looked(&open);
    assert_eq!(
        state(),
        "packs: 1 \u{b7} files whose name is not a pack name: 1"
    );
}

#[test]
fn the_keyboard_goes_from_the_list_to_the_own_folder() {
    let surface = offscreen::start(1240, 760);
    let scratch = Scratch::new("keyboard");
    let kit = scratch.kit(None);
    let open = opened(&surface, &kit);
    tap_key(open.view(), Key::Return);
    settle(&surface);
    assert!(!open.view().get_keys_free(), "no control took the keyboard");
    tap_key(open.view(), Key::Return);
    assert_eq!(*kit.system.shown.borrow(), [scratch.own()]);
}
