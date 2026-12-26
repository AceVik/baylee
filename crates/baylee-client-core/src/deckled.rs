//! A deck with a commander, as a player reads it: the commander stands once,
//! in its own place, and the list beside it holds the other cards.
//!
//! A saved Commander deck is a hundred cards with the commander among them,
//! and so are its rows, its export and what the deck check reads. Drawn as it
//! is stored, the commander stood in its own place and in the list as well,
//! and a player who counted read a hundred and one (25.12.2026). Everything
//! here is for the screen: no saved row, export or message is written from
//! it. The deck builder's half, over its own rows, is
//! `deckbuilder::DeckBuilder::listed`.

use crate::i18n::{Lang, Phrase};
use baylee_core::deckrow::{self, Row};

/// How many cards a deck's list holds, and how many lead it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Led {
    /// The cards beside the commanders: what the list shows.
    pub cards: u32,
    /// The commanders: none, one, or two that lead together.
    pub leaders: u32,
}

impl Led {
    /// A deck of `total` cards, its commanders counted among them, as a
    /// deck's summary says it (`baylee_core::deckdigest::Digest::copies`).
    #[must_use]
    pub fn of_total(total: u32, leaders: usize) -> Self {
        let leaders = u32::try_from(leaders).unwrap_or(u32::MAX);
        Self {
            cards: total.saturating_sub(leaders),
            leaders,
        }
    }

    /// The size in digits: `99 + 1` for a deck with a commander, `60` for one
    /// without.
    #[must_use]
    pub fn brief(self) -> String {
        if self.leaders == 0 {
            self.cards.to_string()
        } else {
            format!("{} + {}", self.cards, self.leaders)
        }
    }

    /// The size in words, `99 + 1 commander`; `None` for a deck nobody leads,
    /// whose size each place says in its own words.
    #[must_use]
    pub fn words(self, lang: Lang) -> Option<String> {
        (self.leaders > 0).then(|| {
            Phrase::DeckWithCommander
                .fill(lang, &[&self.cards.to_string(), &self.leaders.to_string()])
        })
    }

    /// A deck's size on its tile: `60 · SB 15`, and `99 + 1 commander` for a
    /// deck with a commander, which says a sideboard only where it has one.
    #[must_use]
    pub fn with_side(self, lang: Lang, side: u32) -> String {
        match self.words(lang) {
            Some(words) if side == 0 => words,
            words => Phrase::DeckMeta.fill(
                lang,
                &[&words.unwrap_or_else(|| self.brief()), &side.to_string()],
            ),
        }
    }
}

/// A deck's stored rows, parted for the screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parted {
    /// The commanders, each as the one-copy row the deck holds it by, its
    /// printing and note included; a bare row for one the deck has no row of.
    pub leaders: Vec<String>,
    /// The main deck without them: one copy fewer of each commander's first
    /// row, so a second copy, which is a mistake, stays to be seen.
    pub cards: Vec<String>,
}

impl Parted {
    /// Parts `cards`, a deck's main rows, by its `commanders`' names. A
    /// commander the rows do not hold takes nothing out of them: a deck may
    /// be stored either way.
    #[must_use]
    pub fn of(cards: &[String], commanders: &[String]) -> Self {
        let mut rows: Vec<(Option<Row>, &String)> = cards
            .iter()
            .map(|line| (deckrow::parse(line).ok(), line))
            .collect();
        let mut leaders = Vec::with_capacity(commanders.len());
        let mut touched = vec![false; rows.len()];
        for name in commanders {
            let held = rows
                .iter()
                .position(|(row, _)| {
                    row.as_ref()
                        .is_some_and(|row| row.count > 0 && row.name == *name)
                })
                .or_else(|| {
                    // A two-faced card is spelled by its front face or by
                    // both, so ask for the card where the spelling differs.
                    let card = baylee_cards::decks::by_name(name)?;
                    rows.iter().position(|(row, _)| {
                        row.as_ref().is_some_and(|row| {
                            row.count > 0 && baylee_cards::decks::by_name(&row.name) == Some(card)
                        })
                    })
                });
            let leader = held.and_then(|at| {
                let row = rows[at].0.as_mut()?;
                row.count -= 1;
                touched[at] = true;
                Some(Row {
                    count: 1,
                    ..row.clone()
                })
            });
            leaders.push(
                leader
                    .unwrap_or_else(|| Row::plain(1, name.as_str()))
                    .to_string(),
            );
        }
        let cards = rows
            .into_iter()
            .zip(touched)
            .filter_map(|((row, line), touched)| match row {
                Some(row) if touched => (row.count > 0).then(|| row.to_string()),
                _ => Some(line.clone()),
            })
            .collect();
        Self { leaders, cards }
    }

    /// How many cards it holds.
    #[must_use]
    pub fn led(&self) -> Led {
        Led {
            cards: baylee_core::deckdiff::card_count(&self.cards),
            leaders: u32::try_from(self.leaders.len()).unwrap_or(u32::MAX),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| (*line).to_string()).collect()
    }

    #[test]
    fn a_deck_without_a_commander_is_left_alone() {
        let cards = rows(&["4 Lightning Bolt (M11) 149", "not a row", "56 Mountain"]);
        let parted = Parted::of(&cards, &[]);
        assert_eq!(parted.cards, cards);
        assert!(parted.leaders.is_empty());
        let led = Led::of_total(60, 0);
        assert_eq!(led.brief(), "60");
        assert_eq!(led.words(Lang::En), None);
        assert_eq!(led.with_side(Lang::En, 15), "60 · SB 15");
        assert_eq!(led.with_side(Lang::En, 0), "60 · SB 0");
    }

    #[test]
    fn one_commander_leaves_the_list_and_keeps_its_printing() {
        let parted = Parted::of(
            &rows(&[
                "31 Elvish Mystic",
                "1 General Tazri (OGW) 19 *F*",
                "68 Forest",
            ]),
            &rows(&["General Tazri"]),
        );
        assert_eq!(parted.cards, ["31 Elvish Mystic", "68 Forest"]);
        assert_eq!(parted.leaders, ["1 General Tazri (OGW) 19 *F*"]);
        assert_eq!(parted.led(), Led::of_total(100, 1));
        assert_eq!(parted.led().brief(), "99 + 1");
        assert_eq!(parted.led().with_side(Lang::En, 0), "99 + 1 commander");
        assert_eq!(parted.led().with_side(Lang::De, 0), "99 + 1 Commander");
        assert_eq!(
            parted.led().with_side(Lang::En, 3),
            "99 + 1 commander · SB 3"
        );
    }

    #[test]
    fn two_commanders_leave_the_list_together() {
        let parted = Parted::of(
            &rows(&["1 Tymna the Weaver", "98 Plains", "1 Thrasios, Triton Hero"]),
            &rows(&["Thrasios, Triton Hero", "Tymna the Weaver"]),
        );
        assert_eq!(parted.cards, ["98 Plains"]);
        assert_eq!(
            parted.leaders,
            ["1 Thrasios, Triton Hero", "1 Tymna the Weaver"],
            "in the order they were named"
        );
        assert_eq!(
            parted.led().words(Lang::En).as_deref(),
            Some("98 + 2 commanders")
        );
    }

    #[test]
    fn a_surplus_copy_stays_to_be_seen() {
        let named = rows(&["General Tazri"]);
        let parted = Parted::of(&rows(&["3 General Tazri", "97 Forest"]), &named);
        assert_eq!(parted.cards, ["2 General Tazri", "97 Forest"]);
        assert_eq!(parted.leaders, ["1 General Tazri"]);
        assert_eq!(parted.led().brief(), "99 + 1");

        let two = rows(&["1 General Tazri", "1 General Tazri (OGW) 19", "99 Forest"]);
        let parted = Parted::of(&two, &named);
        assert_eq!(parted.cards, ["1 General Tazri (OGW) 19", "99 Forest"]);
        assert_eq!(parted.led().brief(), "100 + 1");
    }

    /// A deck may be stored with its commander beside the rows, and a card
    /// with two faces may be spelled two ways.
    #[test]
    fn a_commander_is_found_by_its_card_and_missed_without_harm() {
        let parted = Parted::of(&rows(&["99 Forest"]), &rows(&["General Tazri"]));
        assert_eq!(parted.cards, ["99 Forest"]);
        assert_eq!(parted.leaders, ["1 General Tazri"]);
        assert_eq!(parted.led().brief(), "99 + 1");

        let (front, whole) = baylee_cards::all()
            .find_map(|def| {
                let [front, back, ..] = def.faces else {
                    return None;
                };
                let whole = format!("{} // {}", front.name, back.name);
                let found = baylee_cards::decks::by_name(&whole)? == def.index
                    && baylee_cards::decks::by_name(front.name)? == def.index;
                found.then(|| (front.name.to_string(), whole))
            })
            .expect("a card with two faces");
        let parted = Parted::of(&[format!("1 {whole}"), "99 Forest".into()], &[front]);
        assert_eq!(parted.cards, ["99 Forest"]);
        assert_eq!(parted.leaders, [format!("1 {whole}")]);
    }
}
