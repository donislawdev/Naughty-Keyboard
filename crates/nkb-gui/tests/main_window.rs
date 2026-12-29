//! The main window as the program wires it - keys and clicks in, commands out,
//! the keyboard taken and handed back - with no screen and no system focus to
//! move.
//!
//! What a page shows and what a key comes to is tested in `nkb-adapters`
//! (`values_page`), with no window. Here the keys go to the window as the system
//! would send them, and the answers are read from the channel, from the window
//! and from a keyboard that records what it was asked.
//!
//! What this cannot do is move a real focus. Whether the system hands the
//! foreground over is measured on live windows.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod keyboard;
#[allow(dead_code)]
mod offscreen;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use keyboard::{Recorded, StandIn, tap, tap_key, tap_with, tap_with_control, type_text};
use nkb_adapters::PackFolders;
use nkb_adapters::theme::theme_named;
use nkb_app::ports::SourceSkipped;
use nkb_gui::dress::Look;
use nkb_gui::live::{self, Command, InUseNow, MainNews};
use nkb_gui::look::{GeneratorsData, MainWindow, Page, SaidKind, ValuesData};
use nkb_gui::main_window::{Elsewhere, Main, Open, Wiring};
use nkb_gui::on_request::{AtASend, InTheWay};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model, SharedString};

/// The main window with a keyboard that records, a worker that is a channel and
/// the packs the program carries, on the pack `whitespace`.
struct Kit {
    main: Rc<Main>,
    keyboard: Rc<Recorded>,
    commands: mpsc::Receiver<Command>,
    in_use: live::InUse,
    /// What the small window was asked to say.
    said: Rc<RefCell<Vec<String>>>,
    went: Rc<RefCell<Vec<Elsewhere>>>,
    /// What the next way elsewhere answers with.
    refusal: Rc<RefCell<Option<String>>>,
}

fn kit() -> Kit {
    kit_with(PackFolders::none())
}

fn kit_with(folders: PackFolders) -> Kit {
    let keyboard = Rc::new(Recorded::default());
    let (asks, commands) = mpsc::channel();
    let in_use = live::in_use();
    *in_use.lock().expect("a fresh lock") = InUseNow {
        pack: Some(String::from("whitespace")),
        pack_name: Some(String::from("Whitespace")),
        next: Some(String::from("leading-space")),
        ..InUseNow::default()
    };
    let said: Rc<RefCell<Vec<String>>> = Rc::default();
    let went: Rc<RefCell<Vec<Elsewhere>>> = Rc::default();
    let refusal: Rc<RefCell<Option<String>>> = Rc::default();
    let main = Main::new(
        Wiring {
            keyboard: Box::new(StandIn(Rc::clone(&keyboard))),
            commands: asks,
            in_use: std::sync::Arc::clone(&in_use),
            folders: Rc::new(RefCell::new(folders)),
            say: Box::new({
                let said = Rc::clone(&said);
                move |line| said.borrow_mut().push(line)
            }),
            go: Box::new({
                let went = Rc::clone(&went);
                let refusal = Rc::clone(&refusal);
                move |to| {
                    went.borrow_mut().push(to);
                    refusal.borrow_mut().take()
                }
            }),
        },
        Look::usual(*theme_named("dark").expect("a theme of the table")),
    );
    // The list with the window, however slow the build that reads it.
    main.set_list_wait(Duration::from_secs(60));
    Kit {
        main,
        keyboard,
        commands,
        in_use,
        said,
        went,
        refusal,
    }
}

impl Kit {
    /// The window opened, as it is once the system gave it the keyboard.
    fn opened(&self) -> Rc<Open> {
        self.main.open();
        let open = self.main.window().expect("the window is open");
        open.take_with(None);
        let _ = self.keyboard.taken();
        open
    }

    fn asked(&self) -> Vec<Command> {
        self.commands.try_iter().collect()
    }
}

/// A folder of packs that could not be read is said, or a pack is missing from
/// the list and nobody knows why. Another sentence takes its place for a while,
/// and it is gone once a person closes it.
#[test]
fn a_folder_that_was_not_read_is_said_until_a_person_closes_it() {
    let _surface = offscreen::start(1240, 760);
    let gone = std::env::temp_dir().join("nkb-no-such-team-folder");
    let folders = PackFolders::new(Ok(gone), Err(SourceSkipped::NotSet));
    let kit = kit_with(folders);
    let open = kit.opened();
    let window = open.view();
    let left_out = window.get_said();
    assert!(left_out.contains("nkb-no-such-team-folder"), "{left_out}");
    assert_eq!(window.get_said_kind(), SaidKind::Warn);

    kit.main.heard(MainNews::Copied {
        said: String::from("copied"),
        done: true,
    });
    assert_eq!(window.get_said(), "copied");
    window.invoke_said_read();
    assert_eq!(window.get_said(), left_out);
    assert_eq!(window.get_said_kind(), SaidKind::Warn);
    window.invoke_said_read();
    assert_eq!(window.get_said(), "");

    // It is there again at the next opening, late as the packs may come.
    open.close();
    slint::platform::update_timers_and_animations();
    kit.main.set_list_wait(Duration::ZERO);
    let open = kit.opened();
    wait_until(|| !open.is_reading());
    assert_eq!(open.view().get_said(), left_out);
}

/// The names in the list, without its groups.
fn packs(window: &MainWindow) -> Vec<String> {
    let lines = window.get_lines();
    lines
        .iter()
        .filter(|line| !line.group)
        .map(|line| line.name.to_string())
        .collect()
}

fn chosen(pack: &str, value: &str) -> Command {
    Command::ChooseValue {
        pack: pack.to_owned(),
        value: value.to_owned(),
    }
}

/// What the event loop does for a person who waits until `done`.
fn wait_until(done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < Duration::from_secs(30), "it never came");
        std::thread::sleep(Duration::from_millis(5));
        slint::platform::update_timers_and_animations();
    }
}

#[test]
fn it_opens_on_the_value_typed_next_and_hands_the_keyboard_back_before_it_goes() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    kit.main.open();
    let open = kit.main.window().expect("the window is open");
    assert_eq!(
        kit.keyboard.taken(),
        ["remember"],
        "remembered before it shows, taken once the system has made it"
    );
    open.take_with(None);
    assert_eq!(kit.keyboard.taken(), ["take"]);
    assert_eq!(kit.main.at_a_send(), AtASend::Holds);
    let window = open.view();
    assert_eq!(
        window.get_window_title(),
        "Naughty Keyboard - main window",
        "in the taskbar, beside the small one"
    );
    assert_eq!(window.get_head().name, "Whitespace");
    assert_eq!(values_of(window).get_detail().name, "Leading space");
    assert!(
        values_of(window).get_detail().next,
        "it is the one typed next"
    );

    let shown = open.clone();
    *kit.keyboard.window_shown.borrow_mut() =
        Some(Box::new(move || shown.view().window().is_visible()));
    tap_key(window, Key::Escape);
    assert!(kit.main.window().is_none());
    assert_eq!(kit.keyboard.taken(), ["give back"]);
    assert_eq!(*kit.keyboard.shown_at_give_back.borrow(), [true]);
    assert_eq!(kit.main.at_a_send(), AtASend::Closed);
    assert_eq!(kit.asked(), [], "looking chooses nothing");

    // Nothing of the window stays once it closed.
    *kit.keyboard.window_shown.borrow_mut() = None;
    let gone = Rc::downgrade(&open);
    drop(open);
    slint::platform::update_timers_and_animations();
    assert!(gone.upgrade().is_none(), "the closed window is still held");
}

#[test]
fn enter_uses_the_value_and_closes_while_a_click_keeps_the_page_to_read() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    type_text(open.view(), "pesel-valid");
    assert_eq!(open.view().get_query(), "pesel-valid");
    assert_ne!(open.view().get_found(), "");
    tap_key(open.view(), Key::Return);
    assert_eq!(kit.asked(), [chosen("locale-pl", "pesel-valid")]);
    assert!(kit.main.window().is_none(), "back to the field at once");
    assert_eq!(kit.keyboard.taken(), ["give back"]);
    slint::platform::update_timers_and_animations();

    let open = kit.opened();
    assert_eq!(open.view().get_query(), "", "every opening starts afresh");
    values_of(open.view()).invoke_pick(0);
    assert!(!values_of(open.view()).get_detail().next);
    values_of(open.view()).invoke_type_next();
    assert_eq!(kit.asked(), [chosen("whitespace", "trailing-space")]);
    assert!(kit.main.window().is_some());
    // The worker did it, and says so.
    kit.in_use.lock().expect("the slot").next = Some(String::from("trailing-space"));
    kit.main.heard(MainNews::InUse);
    assert!(values_of(open.view()).get_detail().next);
}

#[test]
fn escape_leaves_the_search_first_and_ctrl_f_goes_back_to_it() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    let all = packs(open.view());
    type_text(open.view(), "zalgo");
    assert_ne!(packs(open.view()), all);
    tap_key(open.view(), Key::Escape);
    assert_eq!(open.view().get_query(), "");
    assert_eq!(open.view().get_found(), "");
    assert!(
        all.iter().all(|pack| packs(open.view()).contains(pack)),
        "the whole list is back"
    );
    assert!(kit.main.window().is_some());

    // The arrows go to the values and stay there while a person reads.
    tap_key(open.view(), Key::RightArrow);
    assert!(values_of(open.view()).get_in_values());
    tap_with_control(open.view(), "f");
    assert!(!values_of(open.view()).get_in_values(), "back in the list");
    tap_key(open.view(), Key::Escape);
    assert!(kit.main.window().is_none());
}

/// `D231`: a press that types a value finds the keyboard in this window, and it
/// goes back to the field with the window left standing. Once a person has been
/// elsewhere nobody knows which field they mean, and the answer is no.
#[test]
fn the_keyboard_goes_back_for_a_value_only_while_the_field_is_known() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    assert!(kit.main.stand_aside());
    assert_eq!(kit.keyboard.taken(), ["give back"]);
    assert_eq!(kit.main.at_a_send(), AtASend::Away);
    assert!(kit.main.window().is_some(), "it stays");
    assert!(open.view().window().is_visible());

    // A click brings a person back to it.
    open.entered();
    assert_eq!(kit.main.at_a_send(), AtASend::Holds);
    assert!(!kit.main.stand_aside());
    assert_eq!(kit.keyboard.taken(), [""; 0], "and nothing was moved");
    open.close();
    assert_eq!(kit.keyboard.taken(), [""; 0], "there is no field to go to");
    slint::platform::update_timers_and_animations();

    // Asked for from the field again, it knows the field again.
    let open = kit.opened();
    open.left();
    assert_eq!(kit.main.at_a_send(), AtASend::Away);
    kit.main.open();
    assert_eq!(kit.keyboard.taken(), ["remember"]);
    open.take_with(None);
    assert!(kit.main.stand_aside());

    // A hand-back that failed is a no, and the value goes nowhere - the second
    // time too, for the keyboard is here still. The person has not left, so the
    // field is the same one once the system lets it go.
    let open = kit.main.window().expect("open");
    open.left();
    kit.main.open();
    open.take_with(None);
    *kit.keyboard.give_back_fails.borrow_mut() = true;
    assert!(!kit.main.stand_aside());
    assert_eq!(kit.main.at_a_send(), AtASend::Holds);
    assert!(!kit.main.stand_aside());
    *kit.keyboard.give_back_fails.borrow_mut() = false;
    assert!(kit.main.stand_aside());
    assert_eq!(kit.main.at_a_send(), AtASend::Away);
}

/// Where the desktop takes the keyboard only from a window that is hidden, a
/// window that stayed would have the value typed into itself.
#[test]
fn the_window_closes_for_a_value_where_only_hiding_gives_the_keyboard_back() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    *kit.keyboard.by_hiding.borrow_mut() = true;
    let open = kit.opened();
    assert!(kit.main.stand_aside());
    assert_eq!(kit.keyboard.taken(), ["give back"]);
    assert!(kit.main.window().is_none());
    assert!(!open.view().window().is_visible());
    slint::platform::update_timers_and_animations();

    // The keyboard gone and back is no loss of the field there: the shortcut let
    // go says so, and after a real visit elsewhere the desktop knows the field.
    let open = kit.opened();
    open.left();
    open.entered();
    assert!(kit.main.stand_aside());
    assert!(kit.main.window().is_none());
    slint::platform::update_timers_and_animations();

    // Left alone, it is in nobody's way.
    let open = kit.opened();
    open.left();
    assert!(kit.main.stand_aside());
    assert!(kit.main.window().is_some());
}

/// Opened over another window of ours, the keyboard goes back there - and a
/// value typed then would go into a box of the program itself.
#[test]
fn a_value_never_goes_back_to_another_window_of_ours() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    *kit.keyboard.from_ours.borrow_mut() = true;
    let open = kit.opened();
    assert_eq!(kit.main.at_a_send(), AtASend::Holds);
    assert!(!kit.main.stand_aside());
    assert_eq!(kit.keyboard.taken(), [""; 0], "nothing was moved");

    // Asked for again from a field, it knows that field.
    open.left();
    *kit.keyboard.from_ours.borrow_mut() = false;
    kit.main.open();
    open.take_with(None);
    assert!(kit.main.stand_aside());
}

/// The system kept the keyboard in the field at the opening, so nothing said
/// when the person left that field. By the time they click this window they may
/// have worked in another one.
#[test]
fn a_window_that_never_got_the_keyboard_does_not_know_the_field() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    *kit.keyboard.take_fails.borrow_mut() = true;
    let open = kit.opened();
    assert_eq!(kit.main.at_a_send(), AtASend::Away);
    open.entered();
    assert_eq!(kit.main.at_a_send(), AtASend::Holds);
    assert!(!kit.main.stand_aside());
    assert_eq!(kit.keyboard.taken(), [""; 0], "nothing was moved");
}

/// The system has no window to give the keyboard to for a moment after the
/// shortcut. A value asked for in that moment wins: the window would take the
/// keyboard back in the middle of it.
#[test]
fn a_value_asked_for_while_the_window_is_being_made_gives_the_window_up() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    kit.main.open();
    let open = kit.main.window().expect("the window is open");
    assert_eq!(kit.main.at_a_send(), AtASend::Holds);
    assert!(kit.main.stand_aside());
    assert!(!open.is_open());
    assert!(kit.main.window().is_none());
    assert_eq!(kit.keyboard.taken(), ["remember"], "never asked for it");
}

/// The shortcut pressed twice in a row is one opening, and what the system says
/// of the keyboard is acted on once.
#[test]
fn the_keyboard_is_taken_once_for_an_opening() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    kit.main.open();
    kit.main.open();
    let open = kit.main.window().expect("the window is open");
    assert_eq!(kit.keyboard.taken(), ["remember"]);
    open.take_with(None);
    assert_eq!(kit.keyboard.taken(), ["take"]);
    assert!(kit.main.stand_aside());
    open.take_with(None);
    assert_eq!(kit.keyboard.taken(), ["give back"], "not taken back");
}

#[test]
fn asked_for_again_it_stays_as_it_is_and_remembers_only_what_is_new() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    type_text(open.view(), "json");
    kit.main.open();
    let again = kit.main.window().expect("open");
    assert!(Rc::ptr_eq(&open, &again), "one main window");
    assert_eq!(open.view().get_query(), "json");
    assert!(
        !kit.keyboard.taken().contains(&"remember"),
        "it would remember itself as the place to go back to"
    );
}

/// The shortcut that opened the window is still held as it comes, and the keys
/// are let go in the application under test (`OBS-151`).
#[test]
fn the_keys_of_the_shortcut_are_not_held_in_the_search() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    for key in [Key::Alt, Key::Shift] {
        let text = slint::SharedString::from(key);
        let press = WindowEvent::KeyPressed { text };
        open.view().window().dispatch_event(press);
    }
    open.entered();
    type_text(open.view(), "json");
    assert_eq!(open.view().get_query(), "json");
}

#[test]
fn copy_carries_the_value_on_the_page_and_the_window_says_what_came_of_it() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    values_of(open.view()).invoke_copy();
    let asked = kit.asked();
    let [Command::CopyShown(shown)] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    assert_eq!(
        (shown.key.pack.as_str(), shown.key.value.as_str()),
        ("whitespace", "leading-space")
    );
    let news = |said: &str, done| MainNews::Copied {
        said: said.to_owned(),
        done,
    };
    kit.main.heard(news("Copied.", true));
    assert_eq!(open.view().get_said(), "Copied.");
    assert_eq!(open.view().get_said_kind(), SaidKind::Good);
    kit.main.heard(news("Not copied.", false));
    assert_eq!(open.view().get_said_kind(), SaidKind::Bad);
    kit.main
        .heard(MainNews::NotChosen(vec![String::from("Gone.")]));
    assert_eq!(open.view().get_said(), "Gone.");
    open.view().invoke_said_read();
    assert_eq!(open.view().get_said(), "");
}

#[test]
fn what_stops_it_is_said_where_a_person_looks() {
    let _surface = offscreen::start(1240, 760);
    let mut kit = kit();
    *kit.keyboard.take_fails.borrow_mut() = true;
    let open = kit.opened();
    assert!(open.view().get_said().contains("kept elsewhere"));
    assert_eq!(kit.main.at_a_send(), AtASend::Away);

    // Nobody carries out a command any more: said here while the window stays,
    // and in the small window when it goes.
    let (_, nobody) = mpsc::channel();
    drop(std::mem::replace(&mut kit.commands, nobody));
    open.view().invoke_said_read();
    values_of(open.view()).invoke_copy();
    assert_ne!(open.view().get_said(), "");
    assert_eq!(kit.said.borrow().len(), 0);
    tap_key(open.view(), Key::Return);
    assert_eq!(kit.said.borrow().len(), 1);
}

#[test]
fn the_buttons_at_the_edge_go_where_they_say() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    open.view().invoke_turn_to(Page::Tools);
    open.view().invoke_turn_to(Page::Settings);
    open.view().invoke_turn_to(Page::Help);
    open.view().invoke_donate();
    open.view().invoke_add_own();
    *kit.refusal.borrow_mut() = Some(String::from("The browser did not open."));
    open.view().invoke_github();
    assert_eq!(open.view().get_said(), "The browser did not open.");
    open.view().invoke_small_window();
    assert!(kit.main.window().is_none(), "only the small window is left");
    assert_eq!(
        *kit.went.borrow(),
        [
            Elsewhere::Tools,
            Elsewhere::Settings,
            Elsewhere::Help,
            Elsewhere::Donate,
            Elsewhere::Folders,
            Elsewhere::GitHub,
            Elsewhere::SmallWindow
        ]
    );
}

/// Packs that take longer than an opening waits come when they are read, with
/// what a person typed meanwhile.
#[test]
fn packs_read_late_come_into_the_open_window() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    kit.main.set_list_wait(Duration::ZERO);
    let open = kit.opened();
    assert!(open.is_reading());
    assert_ne!(open.view().get_nothing(), "", "it says that it reads");
    type_text(open.view(), "zalgo");
    wait_until(|| !open.is_reading());
    assert_eq!(open.view().get_query(), "zalgo");
    assert_eq!(open.view().get_nothing(), "");
    assert_ne!(packs(open.view()).len(), 0);

    // Said again in another language: the same place, new words.
    kit.main.reword();
    assert!(open.is_reading());
    wait_until(|| !open.is_reading());
    assert_eq!(open.view().get_query(), "zalgo");

    // A window closed meanwhile takes nothing.
    open.close();
    slint::platform::update_timers_and_animations();
    let open = kit.opened();
    open.close();
    let started = Instant::now();
    while started.elapsed() < Duration::from_millis(300) {
        std::thread::sleep(Duration::from_millis(10));
        slint::platform::update_timers_and_animations();
    }
    assert!(kit.main.window().is_none());
}

/// Where only the list or the page fits, a click on a pack shows the page, and
/// the arrows go with it.
#[test]
fn in_a_narrow_window_the_list_and_the_page_take_turns() {
    let surface = offscreen::start(700, 700);
    let kit = kit();
    let open = kit.opened();
    let size = LogicalSize::new(700.0, 700.0);
    surface.dispatch_event(WindowEvent::Resized { size });
    let _ = offscreen::draw(&surface, 700, 700);
    let window = open.view();
    assert!(window.get_one_column());

    type_text(window, "json");
    assert!(window.get_at_list(), "a letter is for the list");
    let first = window
        .get_lines()
        .iter()
        .position(|line| !line.group)
        .expect("a pack");
    window.set_at_list(false);
    window.invoke_pick(i32::try_from(first).expect("a small number"));
    assert!(
        values_of(window).get_in_values(),
        "the arrows are for the page"
    );
    tap_key(window, Key::LeftArrow);
    assert!(window.get_at_list(), "and back to the list");
    tap(window, "x");
    assert!(window.get_at_list());
}

/// The generators' part of the window.
fn values_of(window: &MainWindow) -> ValuesData<'_> {
    window.global::<ValuesData<'_>>()
}

fn form(window: &MainWindow) -> GeneratorsData<'_> {
    window.global::<GeneratorsData<'_>>()
}

fn field(window: &MainWindow, at: usize) -> String {
    let row = form(window).get_fields().row_data(at);
    row.expect("the form has this line").text.to_string()
}

/// Lets the toolkit run what follows a change - the keyboard put in a line.
fn settle(surface: &Rc<MinimalSoftwareWindow>) {
    slint::platform::update_timers_and_animations();
    let _ = offscreen::draw(surface, 1240, 760);
    slint::platform::update_timers_and_animations();
}

#[test]
fn a_limit_is_typed_at_once_and_enter_uses_what_it_makes() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    let window = open.view();
    window.invoke_turn_to(Page::Generators);
    settle(&surface);
    assert_eq!(window.get_page(), Page::Generators);
    assert_eq!(window.get_head().name, "Length limit");
    assert!(!window.get_keys_free(), "the first line has the keyboard");

    // Nothing typed yet, so Enter has nothing to use and closes nothing.
    tap_key(window, Key::Return);
    assert!(kit.main.window().is_some());
    assert_eq!(kit.asked(), []);

    type_text(window, "20x");
    assert_eq!(field(window, 0), "20", "a letter is no part of a limit");
    assert_eq!(window.get_query(), "", "and starts no search");
    assert!(form(window).get_made().row_count() > 3);
    tap_key(window, Key::DownArrow);
    assert_eq!(form(window).get_start(), 1);

    form(window).invoke_use();
    let asked = kit.asked();
    let [Command::UseMade { rule, start }] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    assert!(start.is_some(), "from the second value");
    assert!(
        kit.main.window().is_some(),
        "a click keeps the page to read"
    );

    // The worker did it, and says so: the page marks the value typed next.
    {
        let mut slot = kit.in_use.lock().expect("the slot");
        slot.pack = None;
        slot.made = Some(*rule);
        slot.next.clone_from(start);
    }
    kit.main.heard(MainNews::InUse);
    let next: Vec<bool> = form(window)
        .get_made()
        .iter()
        .map(|line| line.next)
        .collect();
    assert_eq!(next.iter().position(|next| *next), Some(1));

    tap_key(window, Key::Return);
    assert_eq!(kit.asked().len(), 1);
    assert!(kit.main.window().is_none(), "back to the field at once");
}

#[test]
fn the_list_of_generators_is_searched_and_walked_like_every_other() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    let window = open.view();
    window.invoke_turn_to(Page::Generators);
    settle(&surface);
    type_text(window, "7");

    // Back in the list, letters search and the arrows choose.
    tap_with_control(window, "f");
    settle(&surface);
    assert!(window.get_keys_free());
    type_text(window, "date");
    assert_eq!(packs(window), ["Date range"]);
    assert_eq!(window.get_head().name, "Date range");
    assert_eq!(window.get_found(), "Found: 1");
    tap_key(window, Key::Return);
    settle(&surface);
    assert!(!window.get_keys_free(), "Enter goes to the form");
    type_text(window, "2026");
    assert_eq!(field(window, 0), "2026-");

    // Escape clears the search, the page before is as it was left.
    tap_key(window, Key::Escape);
    assert_eq!(window.get_query(), "");
    assert_eq!(packs(window).len(), 3);
    let first = 1;
    window.invoke_pick(first);
    assert_eq!(window.get_head().name, "Length limit");
    assert_eq!(field(window, 0), "7");

    // The values have a search of their own, and the pages turn by key.
    tap_with_control(window, "1");
    settle(&surface);
    assert_eq!(window.get_page(), Page::Values);
    assert_eq!(window.get_head().name, "Whitespace");
    assert!(window.get_keys_free(), "letters search again");
    type_text(window, "zero");
    assert_eq!(window.get_query(), "zero");
}

/// The clipboard keys, each between letters that do arrive, so that a key which
/// stopped arriving at all cannot pass for a refused one.
fn letters_and_the_keys_of_the_clipboard(window: &MainWindow, letters: [&str; 4]) {
    let insert = SharedString::from(Key::Insert);
    tap(window, letters[0]);
    tap_with_control(window, "v");
    tap(window, letters[1]);
    tap_with_control(window, "c");
    tap_with_control(window, "x");
    tap(window, letters[2]);
    tap_with(window, Key::Shift, &insert);
    tap_with(window, Key::Control, &insert);
    tap(window, letters[3]);
}

/// The clipboard is read in one place of the program and this window is not it
/// (`OBS-145`): no line of it types what a clipboard key would bring.
#[test]
fn no_line_of_the_window_answers_to_the_keys_of_the_clipboard() {
    let surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    let window = open.view();
    letters_and_the_keys_of_the_clipboard(window, ["u", "n", "i", "c"]);
    assert_eq!(window.get_query(), "unic");
    tap_with(window, Key::Shift, "O");
    assert_eq!(window.get_query(), "unicO", "Shift types the capital");
    tap_key(window, Key::Backspace);
    assert_eq!(window.get_query(), "unic");

    window.invoke_turn_to(Page::Generators);
    settle(&surface);
    letters_and_the_keys_of_the_clipboard(window, ["1", "2", "3", "4"]);
    assert_eq!(field(window, 0), "1234");
    tap_key(window, Key::Backspace);
    assert_eq!(field(window, 0), "123");
    assert_eq!(kit.asked(), [], "and nothing is copied");
}

/// Asked for while it is in the taskbar, the window comes up on the screen and
/// not with the keyboard and nothing to see (`OBS-183`).
#[test]
fn a_minimized_window_comes_back_on_the_screen_as_it_was() {
    let _surface = offscreen::start(1240, 760);
    let kit = kit();
    let open = kit.opened();
    let window = open.view();
    type_text(window, "uni");
    window.window().set_minimized(true);
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(false));
    open.left();
    assert!(kit.main.window().is_some(), "leaving it closes nothing");
    assert_eq!(kit.keyboard.taken(), Vec::<&str>::new());

    kit.main.open();
    assert!(!window.window().is_minimized());
    assert!(window.window().is_visible());
    assert_eq!(window.get_query(), "uni", "the same opening, not a new one");
    assert_eq!(
        kit.keyboard.taken(),
        ["remember"],
        "the field under test is the one a person came from now"
    );
}
