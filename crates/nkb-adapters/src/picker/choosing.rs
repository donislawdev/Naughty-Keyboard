//! Choosing: what Enter and a click come to.

use super::PackPicker;
use super::listed::Item;
use crate::generator_form::Opening;

/// What Enter (or a click) comes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chosen {
    /// A different pack: the palette opens it, from its first value.
    Pack(String),
    /// The pack already in use: the window closes and the palette keeps its
    /// place - choosing what is open must not send `7 / 34` back to the start.
    InUse,
    /// A value: the palette opens its pack when that is another one, and the
    /// value becomes the one the next press sends. By identifiers, because the
    /// palette sends from the pack it holds and looks the value up there.
    Value { pack: String, value: String },
    /// The restart row: the pack in use from its first value, where a value
    /// chosen would put it - but no value the tester chose, so it does not
    /// become recent (`D106`).
    Restart { pack: String, value: String },
    /// The generator window, opening on what the row offered: the rule the
    /// query reads as, the field's own, or the one in use (`D178`).
    Generator(Opening),
    /// The window the tester's own packs are added in: the pack folders window
    /// of the program, the pack folder window of the extension.
    OwnPacks,
    /// A fold opened or closed: the list changed shape, and the window stays.
    Folded,
    /// No row can be chosen - nothing matches, or nothing loads. The window
    /// stays open, because closing it would look like a choice was made.
    Nothing,
}

impl PackPicker {
    /// What Enter comes to, without doing it - a fold answers nothing here,
    /// because opening it is what [`Self::enter`] does.
    #[must_use]
    pub fn chosen(&self) -> Chosen {
        match self.selected_item() {
            Some(Item::Pack(at)) => {
                let id = &self.packs[at].id;
                if self.in_use.as_deref() == Some(id.as_str()) {
                    Chosen::InUse
                } else {
                    Chosen::Pack(id.clone())
                }
            }
            Some(Item::Value { pack, value } | Item::Recent { pack, value }) => Chosen::Value {
                pack: self.packs[pack].id.clone(),
                value: self.packs[pack].values[value].id.clone(),
            },
            // The first value as the next one: where the restart shortcut puts
            // the sequence. The row stands only over a pack with values.
            Some(Item::Restart(pack)) => {
                self.packs[pack]
                    .values
                    .first()
                    .map_or(Chosen::Nothing, |first| Chosen::Restart {
                        pack: self.packs[pack].id.clone(),
                        value: first.id.clone(),
                    })
            }
            Some(Item::Generator(generator)) => Chosen::Generator(Opening {
                generator,
                rule: self.rule_offered(generator),
            }),
            Some(Item::OwnPacks) => Chosen::OwnPacks,
            // A heading is never selected, so this is "nothing selected".
            Some(Item::Heading(_) | Item::RecentFold) | None => Chosen::Nothing,
        }
    }

    /// Enter: what [`Self::chosen`] says - or, on the fold of the values used
    /// last, which has nothing to choose, opening or closing it.
    pub fn enter(&mut self) -> Chosen {
        if self.selected_item() == Some(Item::RecentFold) {
            self.flip(Item::RecentFold);
            return Chosen::Folded;
        }
        self.chosen()
    }

    /// A click on row `row` of the list as drawn: selects it and says what it
    /// comes to - the fold of the values used last opens or closes. A click
    /// on a row that cannot be chosen chooses nothing and moves nothing.
    pub fn click(&mut self, row: usize) -> Chosen {
        if row < self.visible.len() && self.enabled_at(row) {
            self.selected = Some(row);
            self.enter()
        } else {
            Chosen::Nothing
        }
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
    use crate::picker::test_support::{TODAY, listing, mixed, of_kind, shipped, type_in, value_id};
    use crate::picker::{Badge, Folding, Row, RowKind};

    /// `UX-GUI-007`: the way back to the start of the pack in use stands first
    /// under it, under the action's own name, and it does what the restart
    /// shortcut does - the first value becomes the next one.
    #[test]
    fn the_pack_in_use_opens_with_a_restart_row_that_makes_value_one_next() {
        let next = value_id("whitespace", 3);
        let mut picker = PackPicker::new(Ok(listing()), TODAY, Some("whitespace"), Some(&next))
            .with_restart_key(Some(String::from("Alt+Shift+0")));
        let at = picker.selected().expect("the pack in use is selected");
        picker.unfold();
        let rows = picker.rows();
        assert_eq!(
            rows[at + 1],
            Row {
                kind: RowKind::Restart,
                title: String::from("Restart pack"),
                enabled: true,
                key: Some(String::from("Alt+Shift+0")),
                tree: true,
                child: true,
                ..Row::default()
            },
            "the restart row opens the pack, above value one"
        );
        assert_eq!(rows[at + 2].title, "Trailing space");
        assert_eq!(of_kind(&picker, RowKind::Restart).len(), 1);
        // The next value wears the pill, in the accent's role.
        assert_eq!(
            rows[at + 4].badge,
            Some(Badge {
                text: String::from("next"),
                risky: false,
                current: true
            })
        );
        assert_eq!(
            picker.click(at + 1),
            Chosen::Restart {
                pack: String::from("whitespace"),
                value: value_id("whitespace", 1)
            },
            "value one, as a restart rather than a value chosen (D106)"
        );

        // Another pack, opened, has no restart row: it belongs to the pack in
        // use. Not in a search either.
        let mut other = shipped(Some("whitespace"));
        let unicode = other
            .rows()
            .iter()
            .position(|row| row.title == "Unicode and text")
            .expect("a shipped pack");
        other.toggle(unicode);
        assert!(of_kind(&other, RowKind::Restart).is_empty());
        type_in(&mut picker, "space");
        assert!(of_kind(&picker, RowKind::Restart).is_empty());
    }

    #[test]
    fn a_click_on_a_row_that_cannot_be_chosen_chooses_nothing() {
        let mut picker = mixed();
        assert_eq!(picker.click(7), Chosen::Nothing);
        assert_eq!(picker.selected(), Some(6), "and moves nothing");
        assert_eq!(picker.click(100), Chosen::Nothing);
        assert_eq!(picker.toggle(100), Folding::Nothing);
        assert_eq!(picker.click(8), Chosen::Pack(String::from("unicode-text")));
    }
}
