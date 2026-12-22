//! What a click on the palette asks the worker for.

use std::sync::mpsc::Sender;

use slint::ComponentHandle;

use crate::live::{self, Command, CopyButton};
use crate::{Palette, ValueKey};

/// The clicks of the palette that only ask the worker for something. The worker
/// holds the sequence and the settings, so each click sends a command, as the
/// shortcut of the same action does.
pub(super) fn wire(palette: &Palette, asks: &Sender<Command>) {
    palette.on_copy_next(copy_on_click(
        palette,
        asks,
        Palette::get_next_key,
        CopyButton::Next,
    ));
    palette.on_copy_last(copy_on_click(
        palette,
        asks,
        Palette::get_last_key,
        CopyButton::Last,
    ));
    // The report block's Copy is the report shortcut's action (`D121`).
    palette.on_copy_report(ask_on_click(asks, Command::CopyReport));
    // The arrows that walk the pack without typing (`D120`).
    palette.on_back_one_value(ask_on_click(asks, Command::Back));
    palette.on_skip_value(ask_on_click(asks, Command::Skip));
    // Clipboard mode on and off (`D99`).
    palette.on_choose_route(ask_for_way(asks, live::route_command));
    palette.on_turn_off_clipboard(ask_on_click(asks, Command::TurnOffClipboard));
    // Collapse and expand: the worker owns the switch and remembers it (`D84`).
    palette.on_toggle_compact(ask_on_click(asks, Command::ToggleCompact));
    // The list of shortcuts folds in the window at once, and the worker only
    // remembers it (`D123`).
    live::wire_shortcut_list(palette, asks);
    // The way of meeting the field (`D101`) - the worker holds the choice, and
    // its view brings back the way in effect.
    palette.on_choose_clearing(ask_for_way(asks, live::clearing_command));
}

/// What a click on a Copy button does: reads the key the palette holds beside
/// that button's band and asks the worker, which holds the pack and the
/// clipboard (`D98`) - naming the button, which says "Copied" if the copy
/// goes through (`D121`).
fn copy_on_click(
    palette: &Palette,
    asks: &Sender<Command>,
    key: fn(&Palette) -> ValueKey,
    button: CopyButton,
) -> impl Fn() + 'static {
    let palette = palette.as_weak();
    let asks = asks.clone();
    move || {
        if let Some(command) = palette
            .upgrade()
            .and_then(|palette| live::copy_command(&key(&palette), button))
        {
            // A send that fails is a palette already closing - nobody is left
            // to tell.
            let _ = asks.send(command);
        }
    }
}

/// What a click on a button that needs nothing from the palette does: asks the
/// worker for `command`.
fn ask_on_click(asks: &Sender<Command>, command: Command) -> impl Fn() + 'static {
    let asks = asks.clone();
    // A send that fails is a palette already closing - nobody is left to tell.
    move || drop(asks.send(command.clone()))
}

/// What a click on way `index` of a switch does: asks the worker for what
/// `meaning` says that way means. An index the switch does not show asks for
/// nothing.
fn ask_for_way(
    asks: &Sender<Command>,
    meaning: fn(i32) -> Option<Command>,
) -> impl Fn(i32) + 'static {
    let asks = asks.clone();
    // A send that fails is a palette already closing - nobody is left to tell.
    move |index| {
        if let Some(command) = meaning(index) {
            let _ = asks.send(command);
        }
    }
}
