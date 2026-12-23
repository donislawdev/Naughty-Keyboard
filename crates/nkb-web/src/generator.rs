//! The generators in the panel: the program's generator window (`D178`,
//! `D217`) - a length limit, a range of numbers or a range of days, typed a key
//! at a time, and the values that test it - over the form the program's window
//! walks (`nkb_adapters::generator_form`), and what using the values does to
//! the session.
//!
//! # The window's place is a text, like "Find a value"'s
//!
//! The panel keeps which generator it is, what is typed in its lines, the
//! options chosen, the value the walk starts from and the line with the
//! keyboard as text this module writes ([`opened`], [`Window::write`]), and
//! hands it back with every key press and click. The form is made anew from it
//! each time. Nothing about the window outlives it, and using the values
//! remembers nothing either: the settings still name the pack the tester
//! walked, as the program's do (`D178`).
//!
//! # Typed a key at a time
//!
//! For the reason the query of "Find a value" is (`find.rs`): no text field,
//! so the extension reads no clipboard. Tab is the browser's, as it is the
//! toolkit's in the program's window: the panel draws each line and each
//! choice as something that takes the keyboard. The line that gets it says so
//! with a click on its part. A choice says it with its keys, which name the
//! choice, because a drawing made as it gets the keyboard would take the
//! option from under the click that gave it. A Tab kept here would leave the
//! window's buttons out of the keyboard's reach.

use nkb_adapters::generator_form::{Choice, GeneratorForm, Opening, TypedLine, Use};
use nkb_adapters::i18n::{self, GeneratorLabel, PacksLabel, packs_label};
use nkb_adapters::query::Pressed;
use nkb_core::boundary::Generator;
use nkb_core::calendar::Day;

use crate::find::{Key, key_of};
use crate::imported::Packs;
use crate::json;
use crate::press::held;
use crate::state::{Place, Session, Settings, records};

const GENERATING: &str = "nkb-generating 1";

/// The window as the panel keeps it: the form, and the line the keyboard
/// types into, counted from 0.
#[derive(Debug, Clone)]
pub struct Window {
    form: GeneratorForm,
    at: usize,
}

/// The text of a window just opened on `opening`: the keyboard in the first
/// line, as in the program's window.
pub fn opened(opening: Opening) -> String {
    Window {
        form: GeneratorForm::new(opening),
        at: 0,
    }
    .write()
}

impl Window {
    /// The window `text` keeps. A text of another form, or none, is the length
    /// limit just opened with nothing typed.
    pub fn read(text: &str) -> Self {
        let mut generator = Generator::Length;
        let (mut texts, mut chosen) = (Vec::new(), Vec::new());
        let (mut selected, mut at) = (0, 0);
        let kept = records(text, GENERATING);
        // The panel hands back what this module wrote, so a place that does
        // not read is the first rather than a refusal.
        let place = |digits: &str| digits.parse().unwrap_or(0);
        for record in &kept {
            match record.as_slice() {
                [tag, id] if tag == "generator" => {
                    generator = Generator::parse(id).unwrap_or(generator);
                }
                [tag, typed] if tag == "line" => texts.push(typed.as_str()),
                [tag, option] if tag == "choice" => chosen.push(place(option)),
                [tag, row] if tag == "selected" => selected = place(row),
                [tag, line] if tag == "at" => at = place(line),
                _ => {}
            }
        }
        let mut form = GeneratorForm::typed(generator, &texts, &chosen);
        form.select(selected);
        let at = if at < form.texts().len() { at } else { 0 };
        Self { form, at }
    }

    pub fn write(&self) -> String {
        let mut out = crate::state::Writer::new(GENERATING);
        out.record(&["generator", self.form.generator().id()]);
        for text in self.form.texts() {
            out.record(&["line", text]);
        }
        for option in self.form.chosen_options() {
            out.record(&["choice", &option.to_string()]);
        }
        if let Some(row) = self.form.selected() {
            out.record(&["selected", &row.to_string()]);
        }
        out.record(&["at", &self.at.to_string()]);
        out.done()
    }

    /// What the panel draws of the window, as JSON text.
    pub fn model(&self) -> String {
        let lines = self.form.typed_lines().into_iter().enumerate();
        let selected = self.form.selected();
        let values = self.form.rows().into_iter().enumerate().map(|(at, row)| {
            json::Object::new()
                .text("name", &row.name)
                .text("detail", &row.detail)
                .flag("refused", row.refused)
                .text("side", row.side)
                .flag("selected", selected == Some(at))
                .close()
        });
        json::Object::new()
            .text("heading", i18n::generator_heading(self.form.generator()))
            .text("close", packs_label(PacksLabel::Close))
            .raw(
                "lines",
                &json::array(lines.map(|(at, line)| line_json(&line, self.at == at))),
            )
            .raw(
                "choices",
                &json::array(self.form.choices().iter().map(choice_json)),
            )
            .raw("values", &json::array(values))
            .text("account", &self.form.account())
            .text("empty", &self.form.empty_text())
            .text("use", i18n::generator_label(GeneratorLabel::Use))
            .text(
                "useAction",
                i18n::generator_label(GeneratorLabel::UseAction),
            )
            .flag("usable", self.form.chosen().is_some())
            .raw("hints", &json::array(hints()))
            .close()
    }

    /// One key pressed in the window: `key` as the browser names it, with
    /// the `modifiers` held, as "Find a value" takes them. `choice` is the
    /// choice that has the keyboard, counted from 0, or `None` while a line
    /// has it: the arrows to the sides change the first one then, as in the
    /// program's window, and what is typed goes to the line.
    pub fn key(mut self, key: &str, modifiers: &[String], choice: Option<usize>) -> Acted {
        let stepped = choice.unwrap_or(0);
        match key_of(key, modifiers) {
            Key::Up => self.form.previous(),
            Key::Down => self.form.next(),
            Key::Left => {
                self.form.step(stepped, false);
            }
            Key::Right => {
                self.form.step(stepped, true);
            }
            Key::Enter => return self.used(),
            Key::Escape => return self.closed(),
            Key::Query(press) if choice.is_none() => {
                let taken = self.form.press(self.at, press) != Pressed::NotOurs;
                return self.stays(taken);
            }
            Key::Query(_) | Key::Other => return self.stays(false),
        }
        self.stays(true)
    }

    /// A click on `part` of the window - a line, an option of a choice, a row
    /// of the list, the main action or Close. `at` is the place of the line,
    /// the choice or the row, counted from 0 as the model lists them, and
    /// `option` the place of the option in its choice.
    pub fn click(mut self, part: &str, at: usize, option: usize) -> Acted {
        match part {
            "line" if at < self.form.texts().len() => self.at = at,
            "option" => {
                self.form.choose(at, option);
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
    /// while what is typed makes a rule. Otherwise the action is off, and the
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

/// One line to type into, with whether the keyboard is in it.
fn line_json(line: &TypedLine, keyboard: bool) -> String {
    json::Object::new()
        .text("label", line.label)
        .text("text", &line.text)
        .flag("fault", line.at_fault)
        .flag("keyboard", keyboard)
        .close()
}

/// One choice, with every option it has.
fn choice_json(choice: &Choice) -> String {
    let options = choice.options.iter().enumerate().map(|(at, option)| {
        json::Object::new()
            .text("label", option)
            .flag("on", at == choice.chosen)
            .close()
    });
    json::Object::new()
        .text("label", choice.label)
        .raw("options", &json::array(options))
        .close()
}

/// The keys the window names under its list, in the words the program's
/// window names them: one key has one name in both windows.
fn hints() -> impl Iterator<Item = String> {
    [
        (
            packs_label(PacksLabel::KeyEnter),
            i18n::generator_label(GeneratorLabel::Use),
        ),
        (
            packs_label(PacksLabel::KeyEscape),
            packs_label(PacksLabel::Close),
        ),
        (
            i18n::generator_label(GeneratorLabel::KeyTab),
            i18n::generator_label(GeneratorLabel::OtherField),
        ),
        (
            packs_label(PacksLabel::KeyFold),
            i18n::generator_label(GeneratorLabel::ChangeChoice),
        ),
        (
            packs_label(PacksLabel::KeyArrows),
            i18n::generator_label(GeneratorLabel::StartAt),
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
    /// As JSON text: `generating`, the text to keep, `use`, `close` and `taken`.
    pub fn json(&self) -> String {
        json::Object::new()
            .text("generating", &self.window.write())
            .flag("use", self.used)
            .flag("close", self.close)
            .flag("taken", self.taken)
            .close()
    }
}

/// The main action of the window `text` keeps: the session that walks the
/// values of its rule from the value chosen to start from, as the program's
/// palette does (`D178`). What went out last stays, as at a choice of another
/// pack. A window whose lines make no rule changes nothing.
pub fn choose(session: Session, text: &str, today: Day) -> Session {
    let Some(Use { rule, start }) = Window::read(text).form.chosen() else {
        return session;
    };
    // A place in no pack yet: the values of the rule, from their first.
    let made = Place {
        pack: String::new(),
        version: String::new(),
        position: nkb_core::sequence::Position::NoPack,
        made: Some(rule),
    };
    // Values made for a rule read no pack, so the built-in packs will do.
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
            made: Some(rule),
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
    use nkb_core::boundary::date::parse_day;
    use nkb_core::boundary::{
        self, Content, DateNotation, DateRange, Decimal, FieldRule, Limit, NumberRange, Separator,
        Unit,
    };

    const TODAY: i32 = 20_790;

    /// The text of the window of `generator` with nothing typed.
    fn empty(generator: Generator) -> String {
        opened(Opening {
            generator,
            rule: None,
        })
    }

    /// The text of the window opened on `rule`.
    fn on(rule: FieldRule) -> String {
        opened(Opening {
            generator: Generator::of(rule),
            rule: Some(rule),
        })
    }

    /// The window after `keys`, from the text `text`. `line 1` is the click
    /// the panel's second line makes when it gets the keyboard.
    fn pressed(text: &str, keys: &[&str]) -> Acted {
        let mut acted = Window::read(text).stays(false);
        for &key in keys {
            acted = match key.strip_prefix("line ") {
                Some(at) => acted.window.click("line", at.parse().expect("a place"), 0),
                None => acted.window.key(key, &[], None),
            };
        }
        acted
    }

    /// A key pressed while the choice at `choice` has the keyboard.
    fn on_choice(text: &str, choice: usize, key: &str) -> Acted {
        Window::read(text).key(key, &[], Some(choice))
    }

    fn bytes(least: Option<u32>, most: Option<u32>) -> FieldRule {
        FieldRule::Length(Limit::new(Unit::Bytes, least, most).expect("a limit"))
    }

    fn prices() -> FieldRule {
        let number = |text| Some(Decimal::parse(text).expect("a number"));
        FieldRule::Number(
            NumberRange::new(number("0.01"), number("999.99"), None, Separator::Comma)
                .expect("a range"),
        )
    }

    fn year() -> FieldRule {
        FieldRule::Date(
            DateRange::new(
                parse_day("2026-01-01"),
                parse_day("2026-12-31"),
                DateNotation::DayFirst,
            )
            .expect("a range"),
        )
    }

    #[test]
    fn a_window_comes_back_as_it_was_written_and_opens_on_its_rule() {
        let email = Limit::new(Unit::Bytes, Some(18), Some(50))
            .and_then(|limit| limit.of_content(Content::Email))
            .expect("a limit");
        for rule in [
            bytes(Some(2), Some(50)),
            FieldRule::Length(email),
            prices(),
            year(),
        ] {
            let text = on(rule);
            let window = Window::read(&text);
            assert_eq!(window.write(), text);
            assert_eq!(window.at, 0, "the keyboard in the first line");
            assert_eq!(window.form.chosen().map(|used| used.rule), Some(rule));
            assert!(window.model().contains("\"usable\":true"), "{text}");
        }
        let model = Window::read(&on(bytes(Some(2), Some(50)))).model();
        assert!(
            model.contains("{\"label\":\"Bytes\",\"on\":true}"),
            "{model}"
        );
    }

    #[test]
    fn every_generator_opens_empty_and_a_text_of_another_form_is_the_length_limit() {
        for generator in Generator::ALL {
            let window = Window::read(&empty(generator));
            assert_eq!(window.form.generator(), generator);
            assert!(window.form.chosen().is_none());
            let model = window.model();
            let heading = json::quote(i18n::generator_heading(generator));
            assert!(model.contains(&heading), "{model}");
            assert!(model.contains("\"usable\":false"), "{model}");
        }
        for broken in ["", "nkb-generating 9\ngenerator\tdate\n"] {
            assert_eq!(
                Window::read(broken).write(),
                empty(Generator::Length),
                "{broken:?}"
            );
        }
        // Places and texts this module never writes stay inside the form.
        let odd = "nkb-generating 1\ngenerator\tnumber\nline\tabc\nline\t5\nline\t\nline\t9\n\
                   choice\t7\nchoice\t1\nselected\t99\nat\t9\n";
        let window = Window::read(odd);
        assert_eq!(window.form.texts(), ["", "5", ""]);
        assert_eq!(window.form.chosen_options(), [0]);
        assert_eq!((window.form.selected(), window.at), (Some(0), 0));
    }

    #[test]
    fn the_keys_walk_the_form_as_the_programs_window_does() {
        let typed = pressed(
            &empty(Generator::Length),
            &["5", "0", "line 1", "3", "ArrowRight", "ArrowDown"],
        );
        assert!(typed.taken && !typed.close);
        let window = &typed.window;
        assert_eq!(
            window.form.texts(),
            ["50", "3"],
            "the second line has the keyboard"
        );
        assert_eq!(
            window.form.chosen_options(),
            [1, 0],
            "the right arrow stepped the first choice"
        );
        assert_eq!(window.form.selected(), Some(1));
        // The text keeps all of it, the line with the keyboard too.
        let again = Window::read(&window.write());
        assert_eq!(again.write(), window.write());
        assert_eq!(again.at, 1);

        let used = pressed(&window.write(), &["Enter"]);
        assert!(used.used && used.close && used.taken);
        let closed = pressed(&window.write(), &["Escape"]);
        assert!(closed.close && !closed.used);
        // A letter is no line's, and Tab moves the keyboard: the browser
        // keeps both.
        for key in ["a", "Tab"] {
            let kept = pressed(&window.write(), &[key]);
            assert!(!kept.taken && !kept.close, "{key}");
        }
        // With nothing typed Enter is the window's and does nothing.
        let nothing = pressed(&empty(Generator::Date), &["Enter"]);
        assert!(nothing.taken && !nothing.used && !nothing.close);
    }

    /// The choice with the keyboard is the one its arrows change, and what is
    /// typed there is no line's.
    #[test]
    fn a_choice_with_the_keyboard_takes_the_arrows_and_no_digits() {
        let text = on(bytes(None, Some(50)));
        let stepped = on_choice(&text, 1, "ArrowRight");
        assert!(stepped.taken);
        assert_eq!(stepped.window.form.chosen_options(), [3, 1]);
        let back = on_choice(&stepped.window.write(), 1, "ArrowLeft");
        assert_eq!(back.window.form.chosen_options(), [3, 0]);
        let digit = on_choice(&text, 1, "7");
        assert!(!digit.taken);
        assert_eq!(digit.window.form.texts(), ["50", ""]);
        let down = on_choice(&text, 1, "ArrowDown");
        assert!(down.taken && down.window.form.selected() == Some(1));
        assert!(on_choice(&text, 1, "Enter").used);
        assert!(on_choice(&text, 1, "Escape").close);
        // A choice the generator does not have changes nothing.
        let none = on_choice(&text, 9, "ArrowRight");
        assert_eq!(none.window.form.chosen_options(), [3, 0]);
    }

    #[test]
    fn clicks_choose_the_line_the_option_the_row_and_the_action() {
        let text = on(prices());
        let click = |part, at, option| Window::read(&text).click(part, at, option);
        assert_eq!(click("line", 2, 0).window.at, 2);
        let dot = click("option", 0, 0);
        assert_eq!(dot.window.form.chosen_options(), [0]);
        assert_eq!(click("row", 3, 0).window.form.selected(), Some(3));
        let used = click("use", 0, 0);
        assert!(used.used && used.close);
        assert!(used.json().contains("\"use\":true"), "{}", used.json());
        let closed = click("close", 0, 0);
        assert!(closed.close && !closed.used);
        for (part, at) in [("elsewhere", 0), ("line", 3)] {
            let other = click(part, at, 0);
            assert!(!other.taken && other.window.at == 0, "{part} {at}");
        }
    }

    /// The values of a rule go through the session as a pack's do: typed by
    /// the next press, copied, stepped away from - and the settings never
    /// learn of them (`D178`).
    #[test]
    fn the_values_of_every_rule_are_walked_and_forgotten_as_the_program_does() {
        for rule in [bytes(None, Some(5)), prices(), year()] {
            walked_and_forgotten(rule);
        }
    }

    fn walked_and_forgotten(rule: FieldRule) {
        let values = boundary::values(rule);
        let third = values[2].id();
        let mut window = Window::read(&on(rule));
        window.form.select(2);
        let session = choose(Session::default(), &window.write(), crate::day(TODAY));
        let place = session.place.clone().expect("a place");
        assert_eq!((place.pack.as_str(), place.made), (MADE_SET_ID, Some(rule)));

        // The panel's Copy beside the next value makes it from the rule.
        let text = session.write();
        let reference = format!("{MADE_SET_ID}/{third}");
        assert_eq!(
            crate::value_text("", &text, &reference, TODAY),
            Some(values[2].materialise())
        );
        assert_eq!(
            crate::value_text("", "", &reference, TODAY),
            None,
            "no rule, no value"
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
        assert_eq!(left.place.as_ref().and_then(|place| place.made), Some(rule));
        let last = left.last.clone().expect("a value went out");
        assert_eq!(last.made, Some(rule));
        let side = i18n::made_side(Generator::of(rule), values[2].side());
        assert!(
            last.shown.pills.iter().any(|pill| pill.text == side),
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
            &Packs::read(""),
            left,
            nkb_adapters::BUILT_IN_PACKS[1].0,
            None,
            crate::day(TODAY),
        );
        assert_eq!(chosen.place.and_then(|place| place.made), None);
    }

    #[test]
    fn a_window_whose_lines_make_no_rule_changes_nothing() {
        let session = Session {
            said: vec![crate::model::Said::plain("kept".to_owned())],
            ..Session::default()
        };
        for generator in Generator::ALL {
            let left = choose(session.clone(), &empty(generator), crate::day(TODAY));
            assert_eq!(left, session);
        }
    }
}
