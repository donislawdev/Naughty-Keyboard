//! Which part of the program each callback of the window goes to.

use std::rc::Rc;

use nkb_adapters::help_page::HelpTopic;
use nkb_adapters::settings_page::Topic;
use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::{EventResult, WinitWindowAccessor as _};
use slint::{ComponentHandle as _, SharedString};

use super::{Elsewhere, Open};
use crate::callbacks::{on, on_frame_close, on_line_press, on_press, on_value};
use crate::live::Command;
use crate::look::{
    GeneratorsData, HelpData, Page, Setting, SettingsData, StartData, ToolsData, ValuesData,
};
use crate::trial::TrialKey;
use crate::web_pages::Online;

/// The callbacks of the window.
pub(super) fn wire(open: &Rc<Open>) {
    let window = &open.window;
    window.on_pressed(on_press(open, |open, press| open.press(press)));
    window.on_pick(on_value(open, |open, row| open.pick(row)));
    window.on_fold(on_value(open, |open, row| open.pick(row)));
    window.on_wiped(on(open, |open| open.wipe()));
    window.on_said_read(on(open, |open| open.said_read()));
    window.on_turn_to(on_value(open, |open, page| open.show_page(page)));
    window.on_small_window(on(open, |open| open.to_small()));
    let go = |to: Elsewhere| on(open, move |open| open.go(to));
    window.on_collapse(on(open, |open| open.collapse()));
    window.on_github(go(Elsewhere::Web(Online::Source)));
    window.on_donate(go(Elsewhere::Web(Online::Support)));
    window.on_add_own(on(open, |open| open.show_topic(Topic::Packs)));
    wire_start(open);
    wire_values(open);
    wire_generators(open);
    wire_tools(open);
    wire_settings(open);
    wire_folders(open);
    wire_help(open);
    let window = window.window();
    window.on_close_requested(on_frame_close(open, |open| open.close()));
    // From the backend and not from the view, whose parts are told only while
    // they have the keyboard themselves (`slint.md`).
    let open = Rc::downgrade(open);
    window.on_winit_window_event(move |_, event| {
        open.upgrade()
            .map_or(EventResult::Propagate, |open| open.saw(event))
    });
}

impl Open {
    /// One event of the window, before the toolkit acts on it.
    fn saw(self: &Rc<Self>, event: &WindowEvent) -> EventResult {
        self.main.wiring.keys.saw(event);
        match event {
            WindowEvent::Focused(true) => self.entered(),
            WindowEvent::Focused(false) => self.left(),
            // The toolkit hands these to no view.
            WindowEvent::HoveredFile(_) => self.dragged(true),
            WindowEvent::HoveredFileCancelled => self.dragged(false),
            WindowEvent::DroppedFile(thing) => self.dropped(thing.clone()),
            _ => {}
        }
        EventResult::Propagate
    }
}

/// The callbacks of the start page. The box is told of Shift, which the keys that
/// clear a line hold (`trial`).
fn wire_start(open: &Rc<Open>) {
    let data = open.window.global::<StartData<'_>>();
    let weak = Rc::downgrade(open);
    data.on_typed(move |text, control, alt, shift, meta| {
        weak.upgrade().is_some_and(|open| {
            let key = TrialKey {
                text: text.as_str(),
                control,
                alt,
                shift,
                meta,
            };
            open.start_page().typed(&open.window, key)
        })
    });
    data.on_begin(on(open, |open| open.to_small()));
    data.on_browse(on(open, |open| open.show_page(Page::Values)));
}

/// The callbacks of the page of a pack.
fn wire_values(open: &Rc<Open>) {
    let data = open.window.global::<ValuesData<'_>>();
    data.on_pick(on_value(open, |open, row| {
        if let Ok(row) = usize::try_from(row) {
            open.draw(open.values.pick_value(row));
            open.window.invoke_focus_keys();
        }
    }));
    data.on_copy(on(open, |open| open.ask_here(open.values.copy())));
    data.on_type_next(on(open, |open| open.ask_here(open.values.type_next())));
}

/// The callbacks of the page of the generators.
fn wire_generators(open: &Rc<Open>) {
    let data = open.window.global::<GeneratorsData<'_>>();
    data.on_typed(on_line_press(open, |open, line, press| {
        let (used, changed) = open.generators().typed(line, press);
        open.draw(changed);
        used
    }));
    let choose = on_value(open, |open, (field, option): (i32, i32)| {
        if let (Ok(field), Ok(option)) = (usize::try_from(field), usize::try_from(option)) {
            open.draw(open.generators().choose(field, option));
        }
    });
    data.on_choose(move |field, option| choose((field, option)));
    data.on_pick(on_value(open, |open, row| {
        if let Ok(row) = usize::try_from(row) {
            open.draw(open.generators().start_at(row));
        }
    }));
    data.on_use(on(open, |open| {
        open.ask_here(open.generators().type_these());
    }));
}

/// The callbacks of the page of the settings.
fn wire_settings(open: &Rc<Open>) {
    let data = open.window.global::<SettingsData<'_>>();
    let choose = on_value(open, |open, (what, row): (Setting, i32)| {
        open.choose(what, row);
    });
    data.on_choose(move |what, row| choose((what, row)));
    data.on_allow_assistants(on_value(open, |open, allowed| {
        open.ask_here(Some(Command::Assistants(allowed)));
    }));
    data.on_open_file(on(open, |open| open.main.open_settings_file()));
    data.on_change_shortcut(on_value(open, |open, row| open.change_shortcut(row)));
    data.on_new_key(on_value(open, |open, text: SharedString| {
        open.press_new(&text);
    }));
    data.on_stop_waiting(on(open, |open| {
        open.stop_waiting();
    }));
    data.on_restore_shortcut(on_value(open, |open, row| open.restore_shortcut(row)));
    data.on_restore_shortcuts(on(open, |open| open.restore_shortcuts()));
}

/// The callbacks of the folders packs come from.
fn wire_folders(open: &Rc<Open>) {
    let data = open.window.global::<SettingsData<'_>>();
    data.on_open_own_folder(on(open, |open| open.open_own_folder()));
    data.on_open_team_folder(on(open, |open| open.open_team_folder()));
    data.on_choose_folder(on(open, |open| open.choose_folder()));
    data.on_stop_using_folder(on(open, |open| open.use_folder(None, false)));
    data.on_how_to_write(on(open, |open| open.show_help(HelpTopic::OwnPacks)));
}

/// The callbacks of the page of the help.
fn wire_help(open: &Rc<Open>) {
    let data = open.window.global::<HelpData<'_>>();
    data.on_open_setting(on(open, |open| open.open_what_help_names()));
    data.on_read_more(on(open, |open| open.read_more()));
}

/// The callbacks of the page of the tools.
fn wire_tools(open: &Rc<Open>) {
    let data = open.window.global::<ToolsData<'_>>();
    data.on_typed(on_line_press(open, |open, at, press| {
        open.box_press(at, press)
    }));
    data.on_paste(on_value(open, |open, at| {
        if let Ok(at) = usize::try_from(at) {
            open.paste(at);
        }
    }));
    data.on_clear(on_value(open, |open, at| {
        if let Ok(at) = usize::try_from(at) {
            open.clear_box(at);
        }
    }));
}
