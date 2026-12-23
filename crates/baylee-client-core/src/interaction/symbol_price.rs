//! A price counted in mana symbols: "exile any number of black cards from
//! your graveyard with fifteen or more black mana symbols among their mana
//! costs" (Baron Helmut Zemo).
//!
//! The question states no sum: it bounds how many *cards* are chosen, and an
//! answer that falls short is kept and the rest asked for. "Choose at least
//! 5 cards" is not what the ability says, and a second question about one
//! more card is a surprise, so the client counts the symbols itself, says
//! them and holds the answer back until they are enough.

use baylee_core::color::Color;
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{ChoicePrompt, Pending};
use baylee_view::{PlayerView, PublicObject};

use super::Interaction;
use crate::i18n::{Lang, Phrase};

/// How far the cards picked for such a price reach.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SymbolTally {
    /// The color whose symbols count.
    color: Color,
    /// How many of them the exiled cards have so far.
    pub have: u32,
    /// How many they must have at least.
    pub need: u32,
}

impl SymbolTally {
    /// The question in the player's words.
    pub(super) fn line(self, lang: Lang) -> String {
        Phrase::ExileForSymbols.fill(
            lang,
            &[
                &self.need.to_string(),
                &color_name(self.color).text(lang).to_lowercase(),
                &self.have.to_string(),
            ],
        )
    }

    /// The same count without the question, above the cards to pick from.
    pub(super) fn said(self, lang: Lang) -> String {
        Phrase::SymbolsTally.fill(
            lang,
            &[
                &self.have.to_string(),
                &self.need.to_string(),
                &color_name(self.color).text(lang).to_lowercase(),
            ],
        )
    }
}

/// What the question's price asks for and what each card brings to it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct SymbolPrice {
    color: Color,
    need: u32,
    /// The symbols of the cards an earlier, short answer gave already.
    given: u32,
    /// The symbols of each card offered.
    each: Vec<(ObjectId, u32)>,
}

impl SymbolPrice {
    fn of(asked: &Interaction, view: &PlayerView) -> Option<Self> {
        let Pending::ChooseCards {
            player,
            options,
            prompt: ChoicePrompt::CostExile,
            ..
        } = &asked.pending
        else {
            return None;
        };
        let (color, need) = crate::decision::symbols_wanted(asked.note()?)?;
        // A card given already is not offered again and stays where it is
        // until the whole cost is paid (CR 601.2h): it is the card of that
        // color in the graveyard that the question leaves out.
        let given = view
            .graveyards
            .get(usize::from(player.get()))
            .into_iter()
            .flatten()
            .filter(|card| card.colors.contains(color) && !options.contains(&card.id))
            .map(|card| symbols(card, color))
            .sum();
        let each = options
            .iter()
            .filter_map(|&id| Some((id, symbols(view.object(id)?, color))))
            .collect();
        Some(Self {
            color,
            need: u32::from(need),
            given,
            each,
        })
    }

    fn has(&self, card: ObjectId) -> Option<u32> {
        self.each
            .iter()
            .find_map(|&(id, symbols)| (id == card).then_some(symbols))
    }

    fn tally(&self, picked: impl Iterator<Item = ObjectId>) -> SymbolTally {
        let picked: u32 = picked.filter_map(|card| self.has(card)).sum();
        SymbolTally {
            color: self.color,
            have: self.given + picked,
            need: self.need,
        }
    }

    /// Whether every card offered makes up the sum. Where it does not by this
    /// count, the engine's is another, and its question is answered as it
    /// stands.
    fn can_be_met(&self) -> bool {
        self.tally(self.each.iter().map(|&(id, _)| id)).have >= self.need
    }
}

impl Interaction {
    /// Tells a price counted in mana symbols which cards have how many: the
    /// question names neither the symbols nor their number. Unsaid, the
    /// question is one about a number of cards.
    pub fn know_the_symbols(&mut self, view: &PlayerView) {
        self.symbols = SymbolPrice::of(self, view);
    }

    /// The mana symbols of the cards picked so far, and how many the price
    /// asks for; `None` for a price that counts none.
    #[must_use]
    pub fn symbol_tally(&self) -> Option<SymbolTally> {
        Some(self.symbols.as_ref()?.tally(self.selected()))
    }

    /// How many symbols `card` brings to the price being paid, and of which
    /// color.
    #[must_use]
    pub fn symbols_of(&self, card: ObjectId) -> Option<(Color, u32)> {
        let price = self.symbols.as_ref()?;
        Some((price.color, price.has(card)?))
    }

    /// Whether the cards picked have too few symbols, and more could be had.
    pub(super) fn short_of_symbols(&self) -> bool {
        self.symbols.as_ref().is_some_and(|price| {
            let tally = price.tally(self.selected());
            tally.have < tally.need && price.can_be_met()
        })
    }
}

/// How many mana symbols of `color` are in the mana cost of `card`. A hybrid
/// symbol of that color is one (CR 107.4).
fn symbols(card: &PublicObject, color: Color) -> u32 {
    let Some(face) = card.card else {
        return 0;
    };
    let Some(def) = baylee_cards::by_index(face.index) else {
        return 0;
    };
    let at = usize::from(face.face);
    // Off the stack a split card has the costs of both halves (CR 709.4b),
    // which its mana value tells; any other card has that of the face it shows.
    let whole = def
        .faces
        .get(at)
        .is_some_and(|shown| shown.mana_cost.cmc() == card.mana_value);
    let faces = if whole {
        &def.faces[at..=at]
    } else {
        def.faces
    };
    let count = faces
        .iter()
        .flat_map(|face| face.mana_cost.symbols())
        .filter(|symbol| symbol.colors().contains(color))
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn color_name(color: Color) -> Phrase {
    match color {
        Color::White => Phrase::ColorWhite,
        Color::Blue => Phrase::ColorBlue,
        Color::Black => Phrase::ColorBlack,
        Color::Red => Phrase::ColorRed,
        Color::Green => Phrase::ColorGreen,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::Turn;
    use crate::test_support::{ViewBuilder, printed};
    use baylee_cards_dsl::{AbilityDef, CostPart};
    use baylee_core::color::ColorSet;
    use baylee_core::ids::{CardIndex, PlayerId};
    use baylee_engine::choice::{AnswerFault, PlayerAction};
    use baylee_engine::engine::DecisionNote;

    fn card(name: &str) -> CardIndex {
        baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("`{name}` is in the pool"))
    }

    fn buried(slot: u32, name: &str, mana_value: u32) -> PublicObject {
        let mut object = printed(slot, 0, name, 0);
        object.card.as_mut().expect("a card").index = card(name);
        object.mana_value = mana_value;
        object.colors = ColorSet::from_slice(&[Color::Black]);
        object
    }

    /// The Baron's boast, over a graveyard of `cards`. All but the first
    /// `given` of them are offered.
    fn boast(cards: Vec<PublicObject>, given: usize) -> (Interaction, PlayerView, Vec<ObjectId>) {
        let baron = card("Baron Helmut Zemo");
        let counts = |cost: &baylee_cards_dsl::Cost| {
            cost.parts
                .iter()
                .any(|part| matches!(part, CostPart::ExileForSymbols { .. }))
        };
        let boast = baylee_cards::by_index(baron)
            .and_then(|def| {
                def.abilities_for_face(0).iter().position(|ability| {
                    matches!(ability, AbilityDef::Activated { cost, .. }
                        | AbilityDef::ActivatedConditional { cost, .. } if counts(cost))
                })
            })
            .expect("the Baron boasts");
        let offered: Vec<ObjectId> = cards[given..].iter().map(|card| card.id).collect();
        let view = ViewBuilder::new(2).with_graveyard(0, cards).build();
        let mut asked = Interaction::new(
            Pending::ChooseCards {
                player: PlayerId::new(0),
                options: offered.clone(),
                min: 1,
                max: u8::try_from(offered.len()).expect("a few cards"),
                prompt: ChoicePrompt::CostExile,
                total: None,
            },
            PlayerId::new(0),
        )
        .about(Some(Box::new(DecisionNote {
            source: Some(ObjectId::new(90, 0)),
            printed: Some((baron, 0)),
            ability: Some(u32::try_from(boast).expect("a small index")),
            ..DecisionNote::default()
        })));
        asked.know_the_symbols(&view);
        (asked, view, offered)
    }

    /// `n` more Barons, of three black symbols each.
    fn barons(n: u32) -> Vec<PublicObject> {
        (1..=n)
            .map(|slot| buried(slot, "Baron Helmut Zemo", 3))
            .collect()
    }

    fn line(asked: &Interaction, view: &PlayerView, lang: Lang) -> String {
        asked
            .prompt_in(view)
            .headline(lang, Turn::Mine, None, false)
    }

    /// The line names the symbols, their color and how many are chosen, and
    /// the answer goes only when they are enough: a short one would be kept
    /// and the rest asked for.
    #[test]
    fn a_price_in_mana_symbols_is_counted_and_held_until_it_is_met() {
        let mut cards = barons(5);
        cards.push(buried(9, "Dark Ritual", 1));
        let (mut asked, view, ids) = boast(cards, 0);
        assert_eq!(
            line(&asked, &view, Lang::En),
            "Exile cards from your graveyard with 15 or more black mana symbols among them \
             (chosen: 0 of 15)"
        );
        assert_eq!(asked.symbols_of(ids[0]), Some((Color::Black, 3)));
        assert_eq!(asked.symbols_of(ids[5]), Some((Color::Black, 1)));
        let mut browser = crate::browser::Browser::new();
        browser.follow(&view, Some(&asked));
        let mut counts: Vec<_> = browser
            .rows(&view, Some(&asked), crate::browser::Names::projected())
            .iter()
            .map(|row| row.symbols)
            .collect();
        counts.sort_unstable();
        assert_eq!(
            counts,
            [1, 3, 3, 3, 3, 3].map(|n| Some((Color::Black, n))),
            "each row says its own"
        );
        for &id in ids[..4].iter().chain(&ids[5..]) {
            asked.toggle(id);
        }
        assert!(line(&asked, &view, Lang::En).ends_with("(chosen: 13 of 15)"));
        // The window they are picked in says the same, and its button what is
        // still missing.
        let sum = asked.sum_tally().expect("a sum");
        assert_eq!(sum.said(Lang::En), "13 of 15 black mana symbols");
        assert_eq!(sum.missing(Lang::En).as_deref(), Some("2 more symbols"));
        for lang in Lang::ALL {
            let (said, missing) = (sum.said(lang), sum.missing(lang).expect("two are missing"));
            assert!(
                said.contains("13") && said.contains("15"),
                "{lang:?}: {said}"
            );
            assert!(missing.contains('2'), "{lang:?}: {missing}");
            assert!(!format!("{said}{missing}").contains('{'), "{lang:?}");
        }
        assert!(!asked.can_confirm());
        assert_eq!(asked.answer_fault(), Some(AnswerFault::TotalTooLow));
        assert_eq!(asked.confirm(), None);
        asked.toggle(ids[4]);
        assert!(line(&asked, &view, Lang::En).ends_with("(chosen: 16 of 15)"));
        assert!(asked.can_confirm());
        assert_eq!(
            asked.sum_tally().and_then(|sum| sum.missing(Lang::En)),
            None
        );
        assert!(matches!(
            asked.confirm(),
            Some(PlayerAction::ChooseObjects { objects }) if objects.len() == 6
        ));
        assert!(line(&asked, &view, Lang::De).contains("15 oder mehr schwarzen Manasymbolen"));
        for lang in Lang::ALL {
            let said = line(&asked, &view, lang);
            assert!(
                said.contains("15") && said.contains("16"),
                "{lang:?}: {said}"
            );
            assert!(!said.contains('{'), "{lang:?}: {said}");
        }
    }

    /// Another client may have given a short answer: what it gave counts, and
    /// only the rest is wanted.
    #[test]
    fn cards_given_before_count_towards_the_sum() {
        let (mut asked, view, ids) = boast(barons(6), 4);
        assert!(line(&asked, &view, Lang::En).ends_with("(chosen: 12 of 15)"));
        assert!(!asked.can_confirm());
        asked.toggle(ids[0]);
        assert!(line(&asked, &view, Lang::En).ends_with("(chosen: 15 of 15)"));
        assert!(asked.can_confirm());
    }

    /// A sum this count cannot reach is the engine's to judge: the question
    /// must never be one that nobody can answer.
    #[test]
    fn a_sum_out_of_reach_holds_nothing_back() {
        let (mut asked, _, ids) = boast(barons(2), 0);
        asked.toggle(ids[0]);
        assert!(asked.can_confirm());
    }

    /// Off the stack a split card has the symbols of both halves (CR 709.4b).
    #[test]
    fn a_split_card_brings_the_symbols_of_both_halves() {
        let half = buried(1, "Life", 1);
        assert_eq!(symbols(&half, Color::Black), 0);
        assert_eq!(symbols(&buried(1, "Life", 3), Color::Black), 1);
    }

    /// Every other exile price keeps the line that counts cards.
    #[test]
    fn another_exile_price_still_counts_cards() {
        let (asked, view, _) = boast(barons(5), 0);
        let mut plain = asked.about(None);
        plain.know_the_symbols(&view);
        let said = line(&plain, &view, Lang::En);
        assert!(said.contains("to exile from your graveyard"), "{said}");
        assert_eq!(plain.symbol_tally(), None);
        assert!(!plain.short_of_symbols());
    }
}
