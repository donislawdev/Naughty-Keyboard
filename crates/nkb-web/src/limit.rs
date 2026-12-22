//! "Length limit" in the panel: the program's length limit window (`D178`) -
//! two numbers typed a digit at a time, a unit and the values they give - over
//! the form the program's window walks (`nkb_adapters::limit_form`), and what
//! using the values does to the session.
//!
//! # The window's place is a text, like "Find a value"'s
//!
//! The panel keeps the two numbers, the unit, the value the walk starts from
//! and the number with the keyboard as text this module writes ([`opened`],
//! [`Window::write`]), and hands it back with every key press and click. The
//! form is made anew from it each time. Nothing about the window outlives it,
//! and using the values remembers nothing either: the settings still name the
//! pack the tester walked, as the program's do (`D178`).
//!
//! # Numbers typed a key at a time
//!
//! For the reason the query of "Find a value" is (`find.rs`): no text field,
//! so the extension reads no clipboard. Tab is the browser's, as it is the
//! toolkit's in the program's window: the panel draws each number as a line
//! of its own that takes the keyboard, and the line that gets it says so with
//! a click on its part. A Tab kept here would leave the window's buttons out
//! of the keyboard's reach.

use nkb_adapters::i18n::{self, LimitLabel, PacksLabel, packs_label};
use nkb_adapters::limit_form::{Bound, LimitForm, Opening, Use};
use nkb_adapters::query::Pressed;
use nkb_core::boundary::{Limit, Unit};
use nkb_core::calendar::Day;

use crate::find::{Key, key_of};
use crate::imported::Packs;
use crate::json;
use crate::press::held;
use crate::state::{Place, Session, Settings, records};

const LIMITING: &str = "nkb-limiting 1";

/// The window as the panel keeps it: the form, and the number the keyboard
/// types into.
#[derive(Debug, Clone)]
pub struct Window {
    form: LimitForm,
    at: Bound,
}

/// The text of a window just opened on `limit`, or with nothing typed: the
/// keyboard in the first number, as in the program's window.
pub fn opened(limit: Option<Limit>) -> String {
    Window {
        form: LimitForm::new(limit.map_or(Opening::EMPTY, Opening::of)),
        at: Bound::Most,
    }
    .write()
}

impl Window {
    /// The window `text` keeps. A text of another form, or none, is a window
    /// just opened with nothing typed.
    pub fn read(text: &str) -> Self {
        let mut opening = Opening::EMPTY;
        let (mut selected, mut at) = (0, Bound::Most);
        // The panel hands back what this module wrote, so a number that does
        // not read is no number rather than a refusal.
        let number = |digits: &str| digits.parse().ok();
        for record in records(text, LIMITING) {
            match record.as_slice() {
                [tag, digits] if tag == "most" => opening.most = number(digits),
                [tag, digits] if tag == "least" => opening.least = number(digits),
                [tag, unit] if tag == "unit" => {
                    opening.unit = Unit::parse(unit).unwrap_or(opening.unit);
                }
                [tag, row] if tag == "selected" => selected = row.parse().unwrap_or(0),
                [tag] if tag == "least" => at = Bound::Least,
                _ => {}
            }
        }
        let mut form = LimitForm::new(opening);
        form.select(selected);
        Self { form, at }
    }

    pub fn write(&self) -> String {
        let mut out = crate::state::Writer::new(LIMITING);
        out.record(&["most", self.form.digits(Bound::Most)]);
        out.record(&["least", self.form.digits(Bound::Least)]);
        let unit = Unit::ALL
            .get(self.form.unit_index())
            .copied()
            .unwrap_or(Unit::Graphemes);
        out.record(&["unit", unit.id()]);
        if let Some(row) = self.form.selected() {
            out.record(&["selected", &row.to_string()]);
        }
        if self.at == Bound::Least {
            out.record(&["least"]);
        }
        out.done()
    }

    /// What the panel draws of the window, as JSON text.
    pub fn model(&self) -> String {
        let number = |bound: Bound, part: &str, label: LimitLabel| {
            json::Object::new()
                .text("part", part)
                .text("label", i18n::limit_label(label))
                .text("digits", self.form.digits(bound))
                .flag("fault", self.form.at_fault(bound))
                .flag("keyboard", self.at == bound)
                .close()
        };
        let unit_at = self.form.unit_index();
        let units = Unit::ALL.iter().enumerate().map(|(at, &unit)| {
            json::Object::new()
                .text("label", i18n::limit_unit(unit))
                .flag("on", at == unit_at)
                .close()
        });
        let outside = i18n::limit_side(false);
        let selected = self.form.selected();
        let lines = self.form.lines().into_iter().enumerate().map(|(at, line)| {
            json::Object::new()
                .text("name", &line.name)
                .text("length", &line.length)
                .flag("outside", line.side == outside)
                .text("side", &line.side)
                .flag("selected", selected == Some(at))
                .close()
        });
        json::Object::new()
            .text("heading", i18n::limit_label(LimitLabel::Heading))
            .text("close", packs_label(PacksLabel::Close))
            .raw(
                "numbers",
                &json::array([
                    number(Bound::Most, "most", LimitLabel::Most),
                    number(Bound::Least, "least", LimitLabel::Least),
                ]),
            )
            .text("unit", i18n::limit_label(LimitLabel::Unit))
            .raw("units", &json::array(units))
            .raw("lines", &json::array(lines))
            .text("account", &self.form.account())
            .text("empty", &self.form.empty_text())
            .text("use", i18n::limit_label(LimitLabel::Use))
            .flag("usable", self.form.chosen().is_some())
            .raw("hints", &json::array(hints()))
            .close()
    }

    /// One key pressed in the window: `key` as the browser names it, with
    /// the `modifiers` held, as "Find a value" takes them.
    pub fn key(mut self, key: &str, modifiers: &[String]) -> Acted {
        match key_of(key, modifiers) {
            Key::Up => self.form.previous(),
            Key::Down => self.form.next(),
            Key::Left => {
                self.form.step_unit(false);
            }
            Key::Right => {
                self.form.step_unit(true);
            }
            Key::Enter => return self.used(),
            Key::Escape => return self.closed(),
            Key::Query(press) => {
                let taken = self.form.press(self.at, press) != Pressed::NotOurs;
                return self.stays(taken);
            }
            Key::Other => return self.stays(false),
        }
        self.stays(true)
    }

    /// A click on `part` of the window - a number, a unit, a row of the list,
    /// the main action or Close - with `at` the unit's or the row's place,
    /// counted from 0 as the model lists them.
    pub fn click(mut self, part: &str, at: usize) -> Acted {
        match part {
            "most" => self.at = Bound::Most,
            "least" => self.at = Bound::Least,
            "unit" => {
                self.form.set_unit(at);
            }
            "row" => self.form.select(at),
            "use" => return self.used(),
            "close" => return self.closed(),
            _ => return self.stays(false),
        }
        self.stays(true)
    }

    fn stays(self, taken: bool) -> Acted {
        Acted {
            window: self,
            used: false,
            close: false,
            taken,
        }
    }

    /// The main action: the values go to the session and the window closes -
    /// while the numbers make a limit. Otherwise the action is off, and the
    /// press is the window's all the same.
    fn used(self) -> Acted {
        let used = self.form.chosen().is_some();
        Acted {
            window: self,
            used,
            close: used,
            taken: true,
        }
    }

    fn closed(self) -> Acted {
        Acted {
            close: true,
            ..self.stays(true)
        }
    }
}

/// The keys the window names under its list, in the words the program's
/// window names them: one key has one name in both windows.
fn hints() -> impl Iterator<Item = String> {
    [
        (
            packs_label(PacksLabel::KeyEnter),
            i18n::limit_label(LimitLabel::Use),
        ),
        (
            packs_label(PacksLabel::KeyEscape),
            packs_label(PacksLabel::Close),
        ),
        (
            i18n::limit_label(LimitLabel::KeyTab),
            i18n::limit_label(LimitLabel::OtherNumber),
        ),
        (
            packs_label(PacksLabel::KeyFold),
            i18n::limit_label(LimitLabel::ChangeUnit),
        ),
        (
            packs_label(PacksLabel::KeyArrows),
            i18n::limit_label(LimitLabel::StartAt),
        ),
    ]
    .into_iter()
    .map(|(key, does)| {
        json::Object::new()
            .text("key", key)
            .text("does", does)
            .close()
    })
}

/// What a key press or a click in the window came to.
#[derive(Debug, Clone)]
pub struct Acted {
    pub window: Window,
    /// The values are to be used: [`choose`] with the text the window keeps.
    pub used: bool,
    pub close: bool,
    /// The press was the window's, so the browser does nothing else with it.
    pub taken: bool,
}

impl Acted {
    /// As JSON text: `limiting`, the text to keep, `use`, `close` and `taken`.
    pub fn json(&self) -> String {
        json::Object::new()
            .text("limiting", &self.window.write())
            .flag("use", self.used)
            .flag("close", self.close)
            .flag("taken", self.taken)
            .close()
    }
}

/// The main action of the window `text` keeps: the session that walks the
/// values of its limit from the value chosen to start from, as the program's
/// palette does (`D178`). What went out last stays, as at a choice of another
/// pack. A window whose numbers make no limit changes
/// nothing.
pub fn choose(session: Session, text: &str, today: Day) -> Session {
    let Some(Use { limit, start }) = Window::read(text).form.chosen() else {
        return session;
    };
    // A place in no pack yet: the values of the limit, from their first.
    let made = Place {
        pack: String::new(),
        version: String::new(),
        position: nkb_core::sequence::Position::NoPack,
        made: Some(limit),
    };
    // Values made for a limit read no pack, so the built-in packs will do.
    let none = Packs::read("");
    let Some(mut held) = held(&Settings::default(), none.catalogue(), Some(&made), today) else {
        return session;
    };
    if let Some(start) = start {
        held.advance.choose_next(&start);
    }
    Session {
        place: Some(Place {
            pack: held.pack,
            version: held.version,
            position: held.advance.position(),
            made: Some(limit),
        }),
        last: session.last,
        ..Session::default()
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
    use crate::fake_field::FakeField;
    use nkb_app::advance_sequence::MADE_SET_ID;
    use nkb_core::boundary;

    const TODAY: i32 = 20_790;

    fn none() -> Vec<String> {
        Vec::new()
    }

    /// The window after `keys`, from the text `text`. A key named after a
    /// number is the click the panel's line of that number makes when it gets
    /// the keyboard.
    fn pressed(text: &str, keys: &[&str]) -> Acted {
        let mut acted = Window::read(text).stays(false);
        for &key in keys {
            acted = match key {
                "most" | "least" => acted.window.click(key, 0),
                key => acted.window.key(key, &none()),
            };
        }
        acted
    }

    fn bytes(least: Option<u32>, most: Option<u32>) -> Limit {
        Limit::new(Unit::Bytes, least, most).expect("a limit")
    }

    #[test]
    fn a_window_comes_back_as_it_was_written_and_opens_on_its_limit() {
        let text = opened(Some(bytes(Some(2), Some(50))));
        let window = Window::read(&text);
        assert_eq!(window.write(), text);
        assert_eq!(window.form.digits(Bound::Most), "50");
        assert_eq!(window.form.digits(Bound::Least), "2");
        assert_eq!(window.at, Bound::Most, "the keyboard in the first number");
        let model = window.model();
        assert!(model.contains("\"label\":\"Bytes\",\"on\":true"), "{model}");
        assert!(model.contains("\"usable\":true"), "{model}");
        // Nothing typed, and a text of another form: nothing typed either.
        let empty = Window::read(&opened(None));
        assert!(empty.form.chosen().is_none());
        assert!(empty.model().contains("\"usable\":false"));
        assert_eq!(
            Window::read("nkb-limiting 9\nmost\t5\n").write(),
            opened(None)
        );
    }

    #[test]
    fn the_keys_walk_the_form_as_the_programs_window_does() {
        let typed = pressed(
            &opened(None),
            &["5", "0", "least", "3", "ArrowRight", "ArrowDown"],
        );
        assert!(typed.taken && !typed.close);
        let window = &typed.window;
        assert_eq!(window.form.digits(Bound::Most), "50");
        assert_eq!(
            window.form.digits(Bound::Least),
            "3",
            "the second line has the keyboard"
        );
        assert_eq!(
            window.form.unit_index(),
            1,
            "the right arrow stepped the unit"
        );
        assert_eq!(window.form.selected(), Some(1));
        // The text keeps all of it, the number with the keyboard too.
        let again = Window::read(&window.write());
        assert_eq!(again.write(), window.write());
        assert_eq!(again.at, Bound::Least);

        let used = pressed(&window.write(), &["Enter"]);
        assert!(used.used && used.close && used.taken);
        let closed = pressed(&window.write(), &["Escape"]);
        assert!(closed.close && !closed.used);
        // A letter is no number's, and Tab moves the keyboard: the browser
        // keeps both.
        for key in ["a", "Tab"] {
            let kept = pressed(&window.write(), &[key]);
            assert!(!kept.taken && !kept.close, "{key}");
        }
        // With nothing typed Enter is the window's and does nothing.
        let nothing = pressed(&opened(None), &["Enter"]);
        assert!(nothing.taken && !nothing.used && !nothing.close);
    }

    #[test]
    fn clicks_choose_the_number_the_unit_the_row_and_the_action() {
        let text = opened(Some(bytes(None, Some(10))));
        let least = Window::read(&text).click("least", 0);
        assert_eq!(least.window.at, Bound::Least);
        let unit = Window::read(&text).click("unit", 2);
        assert_eq!(unit.window.form.unit_index(), 2);
        let row = Window::read(&text).click("row", 3);
        assert_eq!(row.window.form.selected(), Some(3));
        let used = Window::read(&text).click("use", 0);
        assert!(used.used && used.close);
        let closed = Window::read(&text).click("close", 0);
        assert!(closed.close && !closed.used);
        let other = Window::read(&text).click("elsewhere", 0);
        assert!(!other.taken);
        assert!(used.json().contains("\"use\":true"), "{}", used.json());
    }

    /// The values of a limit go through the session as a pack's do: typed by
    /// the next press, copied, stepped away from - and the settings never
    /// learn of them (`D178`).
    #[test]
    fn the_values_of_a_limit_are_walked_and_forgotten_as_the_program_does() {
        let limit = bytes(None, Some(5));
        let values = boundary::values(limit);
        let third = values[2].id();
        let mut window = Window::read(&opened(Some(limit)));
        window.form.select(2);
        let session = choose(
            Session::default(),
            &window.write(),
            Day::from_days_since_1970(20_790),
        );
        let place = session.place.clone().expect("a place");
        assert_eq!(
            (place.pack.as_str(), place.made),
            (MADE_SET_ID, Some(limit))
        );

        // The panel's Copy beside the next value makes it from the limit.
        let text = session.write();
        let reference = format!("{MADE_SET_ID}/{third}");
        assert_eq!(
            crate::value_text("", &text, &reference, TODAY),
            Some(values[2].materialise())
        );
        assert_eq!(
            crate::value_text("", "", &reference, TODAY),
            None,
            "no limit, no value"
        );

        // The next press types the value chosen to start from.
        let field = FakeField::keeping_all();
        let settings = Settings::default().write();
        let after = crate::press_with(
            (&settings, "", &text),
            "next-value",
            &field,
            ("", ""),
            TODAY,
        );
        assert_eq!(field.texts(), [values[2].materialise()]);
        let left = Session::read(&after);
        assert_eq!(
            left.place.as_ref().and_then(|place| place.made),
            Some(limit)
        );
        let last = left.last.clone().expect("a value went out");
        assert_eq!(last.made, Some(limit));
        assert!(
            last.shown
                .pills
                .iter()
                .any(|pill| pill.text == i18n::limit_side(values[2].within())),
            "{:?}",
            last.shown.pills
        );
        assert_eq!(
            crate::last_value_text("", &after),
            Some(values[2].materialise())
        );

        // A step to another pack leaves the values for the first pack.
        let kept = vec![settings.clone(), String::new(), after.clone()];
        let stepped: String = crate::step_pack(kept, "next-pack", TODAY);
        assert!(
            stepped.contains(nkb_adapters::BUILT_IN_PACKS[0].0),
            "{stepped}"
        );
        // A choice of a pack does too.
        let (_, chosen) = crate::find::choose(
            Settings::default(),
            &crate::imported::Packs::read(""),
            left,
            nkb_adapters::BUILT_IN_PACKS[1].0,
            None,
            Day::from_days_since_1970(20_790),
        );
        assert_eq!(chosen.place.and_then(|place| place.made), None);
    }

    #[test]
    fn a_window_whose_numbers_make_no_limit_changes_nothing() {
        let session = Session {
            said: vec![crate::model::Said::plain("kept".to_owned())],
            ..Session::default()
        };
        let left = choose(
            session.clone(),
            &opened(None),
            Day::from_days_since_1970(20_790),
        );
        assert_eq!(left, session);
    }
}
