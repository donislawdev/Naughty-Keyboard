//! The Settings window, rendered without a screen, and what its design promises
//! MEASURED rather than trusted (GUI rule 10).
//!
//! # What the design promises (`D225`)
//!
//! - it fits a small laptop screen: the drawn window stays under 720 logical
//!   pixels, the welcome window's measure, with a list of twenty languages -
//!   and, told that this is all the room there is, also with a settings file
//!   that cannot be used and a choice that was not saved. The list gives way
//!   then, and nothing under it is cut off.
//! - nothing runs off the right edge: the gutter at the right stays the ground
//!   of its row on every row.
//! - the list of languages scrolls rather than growing the window, and the
//!   language in use is in view when the window opens.
//!
//! The words are the product's own: the window's code fills them here as it does
//! there. Its own binary for the reason `palette_appearance.rs` gives: one
//! platform per process.

#![allow(clippy::panic, clippy::expect_used)]

#[allow(dead_code)]
mod keyboard;
#[allow(dead_code)]
mod offscreen;

use std::path::PathBuf;
use std::rc::Rc;

use keyboard::StandIn;
use nkb_adapters::SettingsFile;
use nkb_adapters::system_folders::{PickAnswer, PickRequest, ShowAnswer};
use nkb_app::keep_settings::ChangeSaved;
use nkb_gui::live::SettingsNews;
use nkb_gui::pack_folders::FolderSystem;
use nkb_gui::settings::{SettingsView, Wiring};
use nkb_gui::{PickRow, SettingsWindow};
use offscreen::measure;
use slint::{ModelRc, VecModel};

const WIDTH: u32 = 480;
const TALL: u32 = 1000;
/// The usable height of a 1366 x 768 screen with a task bar - the welcome
/// window's measure.
const FITS: u32 = 720;
/// The window's gutter, `Tokens.gutter` - copied for the reason the palette
/// test gives.
const GUTTER: u32 = 16;
const SURFACE: (u8, u8, u8) = (0x14, 0x16, 0x1A);
const ACCENT: (u8, u8, u8) = (0x7A, 0xA2, 0xF7);
/// Fewer rows than this is a corner or a line and not the side of a row. The
/// row itself is as tall as the typeface of the system makes it.
const ROW_AT_LEAST: usize = 12;

/// How many rows the left side of the selected row's outline spans: the whole
/// height of the row when all of it is in view, less its rounded corners.
fn outline(picture: &[offscreen::Pixel]) -> usize {
    (0..TALL)
        .filter(|&y| measure::pixel(picture, WIDTH, GUTTER, y) == ACCENT)
        .count()
}

/// A file manager that is never asked.
struct NoSystem;

impl FolderSystem for NoSystem {
    fn pick(&self, _request: PickRequest, _answer: PickAnswer) {}
    fn show(&self, _folder: &std::path::Path, _answer: ShowAnswer) {}
}

fn view(file: PathBuf) -> Rc<SettingsView> {
    let (commands, _asked) = std::sync::mpsc::channel();
    SettingsView::new(
        SettingsWindow::new().expect("the Settings window must build"),
        Box::new(StandIn::default()),
        Box::new(NoSystem),
        Wiring {
            commands,
            store: SettingsFile::at(file),
            chosen: None,
            reword: Box::new(|| {}),
            open_shortcuts: Box::new(|| {}),
            open_folders: Box::new(|| {}),
        },
        Box::new(|line| panic!("the window said {line:?} in the palette")),
    )
}

/// How tall the window is drawn: the last row that is not the empty buffer.
fn height_of(picture: &[offscreen::Pixel]) -> u32 {
    (0..TALL)
        .rev()
        .find(|&y| measure::pixel(picture, WIDTH, 1, y) != SURFACE)
        .map_or(0, |y| y + 1)
}

fn keeps_its_promises(picture: &[offscreen::Pixel], name: &str) -> u32 {
    let path = offscreen::save(picture, WIDTH, TALL, name);
    let height = height_of(picture);
    assert!(
        height > 0 && height <= FITS,
        "the Settings window is drawn {height} logical pixels tall, more than {FITS}. Look at {}",
        path.display()
    );
    let inked = measure::inked_gutter(picture, WIDTH, height, GUTTER);
    assert!(
        inked.is_empty(),
        "something is drawn in the right gutter on rows {inked:?}. Look at {}",
        path.display()
    );
    height
}

/// Twenty rows, as the list is with every language of the program, the last
/// one in use.
fn twenty() -> ModelRc<PickRow> {
    let rows: Vec<PickRow> = (0..20)
        .map(|row| PickRow {
            title: if row == 0 {
                "Same as the system".into()
            } else {
                slint::format!("Language {row}")
            },
            detail: if row == 0 {
                "English".into()
            } else {
                "".into()
            },
            single_line: row != 0,
            enabled: true,
            current: row == 19,
            ..PickRow::default()
        })
        .collect();
    ModelRc::new(VecModel::from(rows))
}

#[test]
fn the_settings_window_keeps_its_promises() {
    let surface = offscreen::start(WIDTH, TALL);
    let folder = std::env::temp_dir()
        .join("nkb-settings-appearance")
        .join(std::process::id().to_string());
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder of the test");
    let file = folder.join("settings.toml");
    std::fs::write(&file, "schema = 1\n[assistants]\nallowed = true\n").expect("a settings file");

    let view = view(file.clone());
    view.open();
    let first = offscreen::draw(&surface, WIDTH, TALL);
    let few = keeps_its_promises(&first, "settings.png");

    view.window().set_languages(twenty());
    // The rows are placed before the arrows reach one, as they are in the
    // program, where the rows are made once and changed in place (`rows.rs`).
    let _ = offscreen::draw(&surface, WIDTH, TALL);
    view.window().set_language_selected(19);
    let last = offscreen::draw(&surface, WIDTH, TALL);
    let many = keeps_its_promises(&last, "settings-many-languages.png");
    assert!(many > few, "twenty languages take no more room than three");
    let (whole, seen) = (outline(&first), outline(&last));
    assert!(
        whole > ROW_AT_LEAST && seen == whole,
        "the last language is selected and {seen} rows of its outline are in view, of {whole} - \
         the list did not bring it whole into view"
    );

    std::fs::write(&file, "language = \"en\"\n").expect("a settings file without its schema");
    view.heard(SettingsNews::Assistants(ChangeSaved::NotSaved(None)));
    view.window().set_languages(twenty());
    view.window().set_room(FITS as f32);
    let fault = keeps_its_promises(
        &offscreen::draw(&surface, WIDTH, TALL),
        "settings-fault.png",
    );
    assert_eq!(
        fault, FITS,
        "the list did not give way, or the note is cut off"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
