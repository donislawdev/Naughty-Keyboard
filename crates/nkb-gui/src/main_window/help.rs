//! The page of the help on the main window (`D233`): what `help_page` decided,
//! moved into what the view draws, and the ways to it and back.
//!
//! # F1 is about the page a person is on
//!
//! It opens the topic of that page, and Esc goes back there: a person who looked
//! something up goes on where they were. Turned to at the left edge, the help is
//! a page like the others, and Esc does there what it does on them.
//!
//! F1 is a key of this window and never a shortcut of the program: in every other
//! app it is that app's own help.

use std::cell::{RefCell, RefMut};
use std::rc::Rc;

use nkb_adapters::help_page::{Block, HelpPage, HelpTopic, ShortcutsNamed};
use nkb_adapters::i18n;
use nkb_adapters::page::{self, Changed};
use nkb_adapters::thing_list::ThingList;
use nkb_core::hotkeys::HotkeyAction;
use slint::{ComponentHandle as _, ModelRc, VecModel};

use super::topics::Topics;
use super::{Elsewhere, Open};
use crate::live::{InUseNow, in_use_now, wired};
use crate::look::{HelpBlock, HelpData, HelpKind, MainWindow, Page};
use crate::rows::put;
use crate::web_pages::Online;

/// The page, and the blocks of the topic that is shown.
pub struct Help {
    page: RefCell<HelpPage>,
    blocks: Rc<VecModel<HelpBlock>>,
}

impl Help {
    /// Gives the window its blocks, with none in them yet.
    #[must_use]
    pub fn on(window: &MainWindow, page: HelpPage) -> Self {
        let blocks = Rc::default();
        (window.global::<HelpData<'_>>()).set_blocks(ModelRc::from(Rc::clone(&blocks)));
        Self {
            page: RefCell::new(page),
            blocks,
        }
    }

    fn topic(&self) -> HelpTopic {
        self.page.borrow().topic()
    }

    /// Shows a topic, wherever the list is.
    pub fn show(&self, topic: HelpTopic) -> Changed {
        self.page.borrow_mut().show(topic)
    }

    /// The windows speak another language now.
    pub(super) fn reword(&self) -> Changed {
        self.page.borrow_mut().reword()
    }
}

/// The shortcuts as the help names them: every action that does something in this
/// build, in the order a person reads them.
#[must_use]
pub fn shortcuts_of(now: &InUseNow) -> ShortcutsNamed {
    HotkeyAction::READING_ORDER
        .into_iter()
        .filter(|action| wired(*action))
        .map(|action| (action, now.keys_of(action)))
        .collect()
}

fn block(block: Block) -> HelpBlock {
    let of = |kind, name: String, about: String| HelpBlock {
        kind,
        name: name.into(),
        about: about.into(),
        ..HelpBlock::default()
    };
    match block {
        Block::Text(text) => of(HelpKind::Text, text, String::new()),
        Block::Heading(name) => of(HelpKind::Heading, name, String::new()),
        Block::Step {
            number,
            name,
            about,
        } => HelpBlock {
            number: number.to_string().into(),
            ..of(HelpKind::Step, name, about)
        },
        Block::Point { name, about } => of(HelpKind::Point, name, about),
        Block::Keys { name, keys } => of(HelpKind::Keys, name, keys),
        Block::Command(command) => of(HelpKind::Command, command, String::new()),
    }
}

impl Topics for Help {
    fn list(&self) -> RefMut<'_, ThingList> {
        RefMut::map(self.page.borrow_mut(), HelpPage::list_mut)
    }

    fn head(&self) -> page::Head {
        self.page.borrow().head()
    }

    fn draw_topic(&self, window: &MainWindow) {
        let page = self.page.borrow();
        put(&self.blocks, page.blocks().into_iter().map(block).collect());
        let data = window.global::<HelpData<'_>>();
        let setting = page.topic().setting();
        data.set_setting(
            setting
                .map(|topic| i18n::help_opens_settings(i18n::topic_words(topic).0))
                .unwrap_or_default()
                .into(),
        );
        data.set_turn(data.get_turn().wrapping_add(1));
    }

    fn wanted(&self, window: &MainWindow) -> bool {
        window.global::<HelpData<'_>>().get_wanted()
    }

    fn to_topic(&self, window: &MainWindow) {
        window.global::<HelpData<'_>>().set_wanted(true);
    }

    /// The shortcuts it names may be other ones now.
    fn told(&self, now: &InUseNow) -> Changed {
        self.page.borrow_mut().tell(shortcuts_of(now))
    }
}

impl Open {
    pub(super) fn help(&self) -> &Help {
        self.help.get_or_init(|| {
            let now = in_use_now(&self.main.wiring.in_use);
            Help::on(
                &self.window,
                HelpPage::new(HelpTopic::default(), shortcuts_of(&now)),
            )
        })
    }

    /// F1: the help on what a person is looking at. On the help itself it changes
    /// nothing.
    pub(super) fn ask_for_help(&self) {
        let topic = match self.window.get_page() {
            Page::Values => HelpTopic::Values,
            Page::Generators => HelpTopic::Generators,
            Page::Tools => HelpTopic::Tools,
            Page::Settings => HelpTopic::on(self.settings().topic()),
            Page::Start => HelpTopic::FirstSteps,
            Page::Help => return,
        };
        self.show_help(topic);
    }

    /// Goes to a topic of the help, from wherever the window is, and remembers
    /// where that was.
    pub(super) fn show_help(&self, topic: HelpTopic) {
        let from = self.window.get_page();
        let changed = self.help().show(topic);
        self.turn_with(Page::Help, changed);
        if from != Page::Help {
            self.helped_on.set(Some(from));
        }
    }

    /// Back from the help to the page it was asked for on. The answer says
    /// whether it was.
    pub(super) fn back_from_help(&self) -> bool {
        let Some(page) = self.helped_on.get() else {
            return false;
        };
        self.show_page(page);
        true
    }

    /// The button that opens the settings a topic is about.
    pub(super) fn open_what_help_names(&self) {
        if let Some(topic) = self.help().topic().setting() {
            self.show_topic(topic);
        }
    }

    pub(super) fn read_more(&self) {
        self.go(Elsewhere::Web(Online::Site(
            self.help().topic().on_the_web(),
        )));
    }
}
