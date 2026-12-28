//! The pack's name in the palette as a thing to click - its pointer states
//! MEASURED on the rendered palette, and its click followed to the callback.
//! The same for the link under the hint bar, which asks for the shortcuts
//! window (K5.5).
//!
//! # What this proves that reading `list.slint` cannot
//!
//! GUI rule 10: a property can be ignored by the toolkit and look exactly like
//! one that works. The name has two pointer states and one job, and none of
//! them shows in a still picture: the accent under the pointer, the accent
//! going away when the pointer leaves, and a click reaching `open-packs` - the
//! callback the shortcut uses too. The name's own ink is found in the render,
//! so the pointer goes where the name IS, not where a coordinate says it was.
//!
//! Its own binary for the reason `palette_appearance.rs` gives: one platform
//! per process.

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod offscreen;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nkb_adapters::i18n::{self, PaletteLabel};
use nkb_gui::{HeaderLink, HeaderLinkKind, HintRow, Palette, SentValue};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, ModelRc, VecModel};

const WIDTH: u32 = offscreen::PALETTE_WIDTH;
const HEIGHT: u32 = 460;
/// The height of the header's first line, generously: the pack's name, the
/// counter and a button. The links stand under it.
const HEADER: u32 = 40;
/// The header with the line of links under it, generously.
const HEADER_WITH_LINKS: u32 = 80;

/// How much bluer than red a pixel must be to count as the accent's ink.
///
/// Measured by hue rather than by the exact colour, because the name is a thin
/// face at body size and only 7 pixels of it came out exactly `accent`
/// (`0x7A 0xA2 0xF7`, blue 125 over red) - the rest are its strokes blended
/// with the ground. `text-secondary` (`0x9A 0xA4 0xB4`) is 26 bluer than red at
/// full ink and less when blended, so 40 separates the two roles at any
/// coverage above a third.
const BLUER_THAN_RED: u8 = 40;

/// The box the name's ink occupies: the first and last column and row
/// BRIGHTER than the ground, in the left half of the first band.
///
/// Brighter, not merely different: outside the palette's rounded corner the
/// buffer is black, and a box that took the corner in started at (0, 0) and
/// put its "centre" beside the name. Windows happened to land on the name
/// anyway, macOS 27.0 did not - the first run there hovered nothing.
#[derive(Debug)]
struct Ink {
    left: u32,
    right: u32,
    top: u32,
    bottom: u32,
}

fn brightness(p: offscreen::Pixel) -> u32 {
    u32::from(p.r) + u32::from(p.g) + u32::from(p.b)
}

/// The box the pixels of `hits` occupy. With none there is no box, and the test
/// ends with `drawn`, which says what had to be on the picture.
fn box_around(hits: &[(u32, u32)], drawn: &str) -> Ink {
    let xs = hits.iter().map(|&(x, _)| x);
    let ys = hits.iter().map(|&(_, y)| y);
    Ink {
        left: xs.clone().min().expect(drawn),
        right: xs.max().expect(drawn),
        top: ys.clone().min().expect(drawn),
        bottom: ys.max().expect(drawn),
    }
}

fn ink(buffer: &[offscreen::Pixel]) -> Ink {
    let ground = brightness(buffer[(4 * WIDTH + WIDTH / 2) as usize]);
    let hits: Vec<(u32, u32)> = (0..40)
        .flat_map(|y| (0..WIDTH / 2).map(move |x| (x, y)))
        .filter(|&(x, y)| brightness(buffer[(y * WIDTH + x) as usize]) > ground + 60)
        .collect();
    box_around(&hits, "the pack's name is drawn")
}

/// Pixels of the accent's hue inside the name's box - the letters' own ink.
fn accent_in(buffer: &[offscreen::Pixel], at: &Ink) -> usize {
    (at.top..=at.bottom)
        .flat_map(|y| (at.left..=at.right).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let p = buffer[(y * WIDTH + x) as usize];
            p.b > p.r.saturating_add(BLUER_THAN_RED)
        })
        .count()
}

fn pointer(palette: &Palette, event: WindowEvent) {
    palette.window().dispatch_event(event);
}

/// A value that went out last with only its name - all the band needs for its
/// folded heading.
fn named(name: &str) -> SentValue {
    SentValue {
        name: name.into(),
        ..SentValue::default()
    }
}

#[test]
fn the_palette_links_answer_the_pointer_and_open_their_windows() {
    let surface = offscreen::start(WIDTH, HEIGHT);
    let palette = Palette::new().expect("the palette must build");
    palette.set_pack("unicode-text".into());
    palette.set_counter("7 / 34".into());
    palette.set_no_value("Nothing sent yet.".into());
    palette.set_open_packs_label("Find a value".into());
    let opened = Rc::new(Cell::new(0));
    let count = Rc::clone(&opened);
    palette.on_open_packs(move || count.set(count.get() + 1));
    palette.show().expect("the palette must show");

    let rest = offscreen::draw(&surface, WIDTH, HEIGHT);
    let name = ink(&rest);
    let centre = LogicalPosition::new(
        ((name.left + name.right) / 2) as f32,
        ((name.top + name.bottom) / 2) as f32,
    );
    let before = accent_in(&rest, &name);

    // ---- the pointer over the name turns it to the accent --------------------
    pointer(&palette, WindowEvent::PointerMoved { position: centre });
    let hovered = offscreen::draw(&surface, WIDTH, HEIGHT);
    let path = offscreen::save(&hovered, WIDTH, HEIGHT, "palette-opener-hover.png");
    let under = accent_in(&hovered, &name);
    assert!(
        under > before + 20,
        "the pointer over the pack's name changes nothing: {before} accent pixels at rest, \
         {under} under the pointer, pointer at {centre:?} over the ink {name:?}. Look at {}",
        path.display()
    );

    // ---- and it goes away with the pointer ----------------------------------
    pointer(
        &palette,
        WindowEvent::PointerMoved {
            position: LogicalPosition::new((WIDTH - 10) as f32, (HEIGHT - 10) as f32),
        },
    );
    let left = offscreen::draw(&surface, WIDTH, HEIGHT);
    assert!(
        accent_in(&left, &name) <= before,
        "the accent stayed after the pointer left the name"
    );
    assert_eq!(opened.get(), 0, "moving the pointer opened the pack window");

    // ---- a click on the name opens the pack window, once --------------------
    let press = |palette: &Palette, at: LogicalPosition| {
        pointer(palette, WindowEvent::PointerMoved { position: at });
        pointer(
            palette,
            WindowEvent::PointerPressed {
                position: at,
                button: PointerEventButton::Left,
            },
        );
        pointer(
            palette,
            WindowEvent::PointerReleased {
                position: at,
                button: PointerEventButton::Left,
            },
        );
    };
    press(&palette, centre);
    assert_eq!(
        opened.get(),
        1,
        "a click on the pack's name did not open the pack window"
    );

    // ---- a click beside it does not --------------------------------------------
    // In the middle of the band, between the name and the counter: since UX4
    // the right end holds the collapse button, which asks for something else.
    press(&palette, LogicalPosition::new((WIDTH / 2) as f32, centre.y));
    assert_eq!(
        opened.get(),
        1,
        "a click beside the name opened the pack window"
    );

    // ---- the heading of the next band opens nothing (the owner's point 3) ---
    // Until 2026-10-07 it opened the value window too, and two ways in one
    // window for one window was the complaint. Found as the ink its words add,
    // like the link below: the band shows only its heading at the end of a
    // pack, so the words are the only difference. The pointer over it adds no
    // accent either - a heading that lit up would still invite the click.
    palette.set_next_has_value(false);
    palette.set_has_next(true);
    palette.set_next_heading("".into());
    let no_words = offscreen::draw(&surface, WIDTH, HEIGHT);
    palette.set_next_heading("Next: end of pack (34/34)".into());
    let words = offscreen::draw(&surface, WIDTH, HEIGHT);
    let heading = added(&no_words, &words);
    assert!(
        heading.bottom - heading.top < 30,
        "the heading's words changed more than one line of the palette: {heading:?}"
    );
    let on_heading = LogicalPosition::new(
        ((heading.left + heading.right) / 2) as f32,
        ((heading.top + heading.bottom) / 2) as f32,
    );
    pointer(
        &palette,
        WindowEvent::PointerMoved {
            position: on_heading,
        },
    );
    assert_eq!(
        accent_in(&offscreen::draw(&surface, WIDTH, HEIGHT), &heading),
        accent_in(&words, &heading),
        "the next band's heading lights up under the pointer, so it still invites a click"
    );
    press(&palette, on_heading);
    assert_eq!(
        opened.get(),
        1,
        "a click on the next band's heading opened the value window - the pack's name is \
         the one way in by the pointer"
    );
    palette.set_has_next(false);

    // ---- the heading of the last value folds it (the owner's point 7) -------
    // Found as the ink its words add, like the link below. Its own callback,
    // once per click, and the value window stays shut: the fold shows more
    // of this window, it does not open another. The pointer over it lights
    // the heading in the accent, as it does a link, so the click is invited.
    let folds = Rc::new(Cell::new(0));
    let count = Rc::clone(&folds);
    palette.on_toggle_last_sent(move || count.set(count.get() + 1));
    palette.set_has_value(true);
    palette.set_sent_value(named("Three zero-width spaces"));
    palette.set_last_sent_label("".into());
    let no_words = offscreen::draw(&surface, WIDTH, HEIGHT);
    palette.set_last_sent_label("Last sent".into());
    let words = offscreen::draw(&surface, WIDTH, HEIGHT);
    let fold = added(&no_words, &words);
    assert!(
        fold.bottom - fold.top < 30,
        "the heading's words changed more than one line of the palette: {fold:?}"
    );
    let on_fold = LogicalPosition::new(
        ((fold.left + fold.right) / 2) as f32,
        ((fold.top + fold.bottom) / 2) as f32,
    );
    pointer(&palette, WindowEvent::PointerMoved { position: on_fold });
    assert!(
        accent_in(&offscreen::draw(&surface, WIDTH, HEIGHT), &fold) > accent_in(&words, &fold) + 10,
        "the heading of the last value does not answer the pointer, so nothing says it folds"
    );
    press(&palette, on_fold);
    assert_eq!(
        (folds.get(), opened.get()),
        (1, 1),
        "a click on the heading of the last value did not ask to fold it once, or opened the \
         value window"
    );
    palette.set_has_value(false);

    // ---- the link under the hint bar: the same states, its own callback ------
    // In this test rather than a second one, because the platform may be
    // installed once per process. The link is found as the ink its words add
    // to the palette - the same render with the words and without them - so the
    // pointer goes where the link IS.
    let asked = Rc::new(Cell::new(0));
    let place = Rc::new(Cell::new(-1));
    let count = Rc::clone(&asked);
    let which = Rc::clone(&place);
    palette.on_open_shortcuts(move |at| {
        count.set(count.get() + 1);
        which.set(at);
    });
    palette.set_hints(ModelRc::new(VecModel::from(vec![
        HintRow {
            key: "Alt+Shift+N".into(),
            action: "Next value".into(),
        },
        HintRow {
            key: "Alt+Shift+Space".into(),
            action: "Find a value".into(),
        },
    ])));
    // The row of links is there before it has words, as it is in the product, where the
    // legend always gives it the way into the shortcuts window: a row that came and
    // went would move everything below it.
    palette.set_shortcuts_links(ModelRc::new(VecModel::from(vec!["".into()])));
    let without = offscreen::draw(&surface, WIDTH, HEIGHT);
    palette.set_shortcuts_links(ModelRc::new(VecModel::from(vec![
        "Change shortcuts".into(),
    ])));
    let with = offscreen::draw(&surface, WIDTH, HEIGHT);
    let path = offscreen::save(&with, WIDTH, HEIGHT, "palette-link.png");
    let link = added(&without, &with);
    assert!(
        link.bottom - link.top < 30 && link.right - link.left < WIDTH / 2,
        "the link's words changed more than one line of the palette: {link:?}. Look at {}",
        path.display()
    );
    let centre = LogicalPosition::new(
        ((link.left + link.right) / 2) as f32,
        ((link.top + link.bottom) / 2) as f32,
    );
    let before = accent_in(&with, &link);
    pointer(&palette, WindowEvent::PointerMoved { position: centre });
    let hovered = offscreen::draw(&surface, WIDTH, HEIGHT);
    let hover_path = offscreen::save(&hovered, WIDTH, HEIGHT, "palette-link-hover.png");
    let under = accent_in(&hovered, &link);
    assert!(
        under > before + 20,
        "the pointer over the link changes nothing: {before} accent pixels at rest, {under} \
         under the pointer, pointer at {centre:?} over the ink {link:?}. Look at {}",
        hover_path.display()
    );
    press(&palette, centre);
    // One opening of the value window so far - the pack's name - and the link
    // must not add a second.
    assert_eq!(
        (asked.get(), opened.get()),
        (1, 1),
        "a click on the link did not ask for the shortcuts window once, or opened the pack \
         window. Look at {}",
        path.display()
    );
    // A click on the hint bar above it asks for nothing.
    press(
        &palette,
        LogicalPosition::new(centre.x, (link.top - 12) as f32),
    );
    assert_eq!(
        (asked.get(), opened.get()),
        (1, 1),
        "a click on the hint bar above the link asked for a window"
    );
    assert_eq!(place.get(), 0, "the first link is not at place 0");

    // ---- two links, where the desktop does not know the program (`D145` point 68) ----
    // The second stands beside the first on the same line and answers with its own
    // place, so a click on either means the link that was drawn there.
    palette.set_shortcuts_links(ModelRc::new(VecModel::from(vec![
        "Change shortcuts".into(),
        "".into(),
    ])));
    let one = offscreen::draw(&surface, WIDTH, HEIGHT);
    palette.set_shortcuts_links(ModelRc::new(VecModel::from(vec![
        "Change shortcuts".into(),
        "Enable global shortcuts".into(),
    ])));
    let two = offscreen::draw(&surface, WIDTH, HEIGHT);
    let second = added(&one, &two);
    offscreen::save(&two, WIDTH, HEIGHT, "palette-links.png");
    assert!(
        second.bottom - second.top < 30 && second.left >= link.right && second.right <= WIDTH,
        "the second link does not stand beside the first on one line: {second:?}, the first          is {link:?}"
    );
    press(
        &palette,
        LogicalPosition::new(
            ((second.left + second.right) / 2) as f32,
            ((second.top + second.bottom) / 2) as f32,
        ),
    );
    assert_eq!(
        (asked.get(), place.get()),
        (2, 1),
        "a click on the second link"
    );
    press(&palette, centre);
    assert_eq!(
        (asked.get(), place.get()),
        (3, 0),
        "a click on the first link"
    );

    // ---- the links in the header: GitHub, Donate and About, one callback ----
    // At the top since the owner's points of 2026-10-14, on a line of their own
    // under the pack's name. Every box is found before the first click, because
    // the pointer lights the link it stays over.
    let windows_asked = asked.get();
    let clicked: Rc<RefCell<Vec<HeaderLinkKind>>> = Rc::default();
    let record = Rc::clone(&clicked);
    palette.on_open_link(move |link| record.borrow_mut().push(link));
    let links = nkb_gui::header_links::links();
    let boxes = link_boxes(&surface, &palette, &links, &name);
    for (index, (link, path)) in boxes.iter().enumerate() {
        press(
            &palette,
            LogicalPosition::new(
                ((link.left + link.right) / 2) as f32,
                ((link.top + link.bottom) / 2) as f32,
            ),
        );
        let wanted: Vec<HeaderLinkKind> = links[..=index].iter().map(|l| l.kind).collect();
        assert_eq!(
            (clicked.borrow().clone(), asked.get(), opened.get()),
            (wanted, windows_asked, 1),
            "a click on {:?} did not hand back that link once, or asked for another window. \
             Look at {}",
            links[index].kind,
            path.display()
        );
    }
}

/// Where each link of the header stands, found as the ink its words add when
/// the links come one by one from the left - and that each stands under the
/// pack's `name`, after the one before it.
fn link_boxes(
    surface: &Rc<MinimalSoftwareWindow>,
    palette: &Palette,
    links: &[HeaderLink],
    name: &Ink,
) -> Vec<(Ink, std::path::PathBuf)> {
    let show = |links: &[HeaderLink]| {
        palette.set_header_links(ModelRc::new(VecModel::from(links.to_vec())));
        offscreen::draw(surface, WIDTH, HEIGHT)
    };
    let mut boxes: Vec<(Ink, std::path::PathBuf)> = Vec::new();
    // The line is there before its first words.
    let mut before = show(&[HeaderLink {
        kind: HeaderLinkKind::Tools,
        text: "".into(),
    }]);
    for (index, link) in links.iter().enumerate() {
        let after = show(&links[..=index]);
        let drawn = added(&before, &after);
        let path = offscreen::save(
            &after,
            WIDTH,
            HEIGHT,
            &format!("palette-header-links-{index}.png"),
        );
        assert!(
            drawn.top > name.bottom && drawn.bottom < HEADER_WITH_LINKS && drawn.right < WIDTH - 1,
            "{:?} does not stand in the header under the pack's name {name:?}: {drawn:?}. \
             Look at {}",
            link.kind,
            path.display()
        );
        match boxes.last() {
            // The line starts in the column the pack's name starts in.
            None => assert!(
                drawn.left.abs_diff(name.left) <= 2,
                "the first link starts at {drawn:?} and the pack's name at {name:?}"
            ),
            Some((last, _)) => assert!(
                drawn.left > last.right,
                "{:?} does not stand after the link before it: {drawn:?} beside {last:?}. \
                 Look at {}",
                link.kind,
                path.display()
            ),
        }
        boxes.push((drawn, path));
        before = after;
    }
    boxes
}

/// The shipped pack names, read the way the palette shows them: the `name` of
/// each pack's own table, which is the first `name` in its file.
fn shipped_names() -> Vec<String> {
    nkb_adapters::BUILT_IN_PACKS
        .iter()
        .filter_map(|(_, text)| {
            let line = text.lines().find(|line| line.starts_with("name"))?;
            let value = line.split_once('=')?.1.trim();
            Some(value.trim_matches('"').to_owned())
        })
        .collect()
}

/// Whether two renders agree in every pixel of the header right of `from`, or
/// left of it when `left` is set.
fn header_agrees(a: &[offscreen::Pixel], b: &[offscreen::Pixel], from: u32, left: bool) -> bool {
    (0..HEADER).all(|y| {
        (0..WIDTH).filter(|&x| (x >= from) != left).all(|x| {
            let (p, q) = (a[(y * WIDTH + x) as usize], b[(y * WIDTH + x) as usize]);
            (p.r, p.g, p.b) == (q.r, q.g, q.b)
        })
    })
}

/// The header with its real words. The links stand on a line of their own and
/// take nothing from the line above them: until 2026-12-28 they stood beside
/// the pack's name, and in Polish the name was down to three dots. A name too
/// long for the line gives way to the counter and Collapse, never they to it.
#[test]
fn every_pack_name_stands_whole_and_the_links_take_no_room_from_it() {
    let surface = offscreen::start(WIDTH, HEIGHT);
    let palette = Palette::new().expect("the palette must build");
    palette.set_no_value("Nothing sent yet.".into());
    palette.show().expect("the palette must show");
    let names = shipped_names();
    assert!(names.len() >= 18, "read only {} pack names", names.len());
    let draw = |name: &str| {
        palette.set_pack(name.into());
        offscreen::draw(&surface, WIDTH, HEIGHT)
    };
    // Alone on its line, where every name is whole.
    let alone: Vec<_> = names.iter().map(|name| draw(name)).collect();
    palette.set_counter("17 / 34".into());
    // The word after it, as the palette shows it (`UX-GUI-103`).
    palette.set_counter_word(i18n::label(PaletteLabel::CounterWord).into());
    palette.set_collapse_label(i18n::label(PaletteLabel::Collapse).into());
    nkb_gui::header_links::show(&palette);
    for (name, alone) in names.iter().zip(&alone) {
        let full = draw(name);
        let end = title_end(alone);
        assert!(
            header_agrees(alone, &full, end + 1, true),
            "the pack name {name:?} is cut short, {end} pixels wide. Look at {}",
            offscreen::save(&full, WIDTH, HEIGHT, "palette-header-name.png").display()
        );
    }

    let short = draw(&names[0]);
    // Where the counter starts: nothing of a name reaches it.
    palette.set_counter("".into());
    let counter = added(&draw(&names[0]), &short).left;
    palette.set_counter("17 / 34".into());
    let long = draw(&names.concat());
    assert!(
        header_agrees(&short, &long, counter, false),
        "a pack name longer than the line moved or cut the counter or Collapse - the name is \
         the one to give way. Look at {}",
        offscreen::save(&long, WIDTH, HEIGHT, "palette-header-long-name.png").display()
    );
}

/// The last column with ink on the header's first line, where only the pack's
/// name and its mark stand.
fn title_end(header: &[offscreen::Pixel]) -> u32 {
    let ground = brightness(header[(4 * WIDTH + WIDTH / 2) as usize]);
    (0..WIDTH)
        .rev()
        .find(|&x| (4..HEADER).any(|y| brightness(header[(y * WIDTH + x) as usize]) > ground + 60))
        .expect("the pack's name is drawn")
}

/// The gear is the one link with no words, so its name stands in a tip while
/// the pointer rests on it (`D225`). The tip of an arrow is measured the same
/// way in `palette_appearance.rs`, which says why it is drawn to be believed.
#[test]
fn the_gear_says_its_name_in_a_tip_under_the_pointer() {
    let surface = offscreen::start(WIDTH, HEIGHT);
    let palette = Palette::new().expect("the palette must build");
    palette.set_pack("whitespace".into());
    palette.set_counter("17 / 34".into());
    palette.set_collapse_label(i18n::label(PaletteLabel::Collapse).into());
    palette.set_no_value("Nothing sent yet.".into());
    palette.show().expect("the palette must show");
    let links = nkb_gui::header_links::links();
    let (gear, others) = links.split_last().expect("the gear stands last");
    assert_eq!(gear.kind, HeaderLinkKind::Settings);
    palette.set_header_links(ModelRc::new(VecModel::from(others.to_vec())));
    let bare = offscreen::draw(&surface, WIDTH, HEIGHT);
    palette.set_header_links(ModelRc::new(VecModel::from(links.clone())));
    let drawn = offscreen::draw(&surface, WIDTH, HEIGHT);
    let gear = added(&bare, &drawn);

    let away = LogicalPosition::new(WIDTH as f32 - 2.0, HEIGHT as f32 - 2.0);
    offscreen::point(palette.window(), away);
    let before = offscreen::draw(&surface, WIDTH, HEIGHT);
    let on_it = LogicalPosition::new(
        ((gear.left + gear.right) / 2) as f32,
        ((gear.top + gear.bottom) / 2) as f32,
    );
    offscreen::point(palette.window(), on_it);
    let lit = offscreen::draw(&surface, WIDTH, HEIGHT);
    let changed = added(&before, &lit);
    assert!(
        changed.left >= gear.left && changed.right <= gear.right,
        "the pointer on the gear changed something else: {changed:?} against {gear:?}"
    );
    // Slint's tip waits half a second after the pointer stops.
    std::thread::sleep(std::time::Duration::from_millis(700));
    slint::platform::update_timers_and_animations();
    let after = offscreen::draw(&surface, WIDTH, HEIGHT);
    let path = offscreen::save(&after, WIDTH, HEIGHT, "palette-tip-gear.png");
    let tip = added(&lit, &after);
    assert!(
        tip.bottom > gear.bottom && tip.right - tip.left > 2 * (gear.right - gear.left),
        "no name stands under the gear: {tip:?} against {gear:?}. Look at {}",
        path.display()
    );
}

/// The box of the pixels that differ between two renders of the same palette.
fn added(before: &[offscreen::Pixel], after: &[offscreen::Pixel]) -> Ink {
    let hits: Vec<(u32, u32)> = (0..HEIGHT)
        .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let (a, b) = (
                before[(y * WIDTH + x) as usize],
                after[(y * WIDTH + x) as usize],
            );
            (a.r, a.g, a.b) != (b.r, b.g, b.b)
        })
        .collect();
    box_around(&hits, "the link's words are drawn")
}
