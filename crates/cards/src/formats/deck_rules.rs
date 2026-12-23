//! What the leaders of a Commander deck let it hold beyond the format's own
//! rules ([`DeckRule`], CR 101.1, 903.5).
//!
//! One answer for the validator, the client's deck builder and the gateway: a
//! card in the deck because its commander says so is no problem anywhere.

use super::{Limits, Shape, shape_of};
use baylee_cards_dsl::{CardDef, DeckRule};
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::CardIndex;

pub(super) fn definitions(cards: &[CardIndex]) -> Vec<&'static CardDef> {
    cards
        .iter()
        .filter_map(|card| crate::by_index(*card))
        .collect()
}

fn rules<'a>(leaders: &'a [&'static CardDef]) -> impl Iterator<Item = DeckRule> + 'a {
    leaders
        .iter()
        .flat_map(|leader| leader.deck_rules.iter().copied())
}

/// [`super::limits_of`] for a deck led by these cards: "no maximum deck size"
/// leaves the format's number as the minimum.
#[must_use]
pub fn limits_led_by(format: &str, leaders: &[CardIndex]) -> Option<Limits> {
    let limits = super::limits_of(format)?;
    Some(if shape_of(format) == Some(Shape::Commander) {
        led_limits(limits, &definitions(leaders))
    } else {
        limits
    })
}

/// `limits` as these leaders change them.
pub(super) fn led_limits(limits: Limits, leaders: &[&'static CardDef]) -> Limits {
    Limits {
        exact: limits.exact && !rules(leaders).any(|rule| rule == DeckRule::NoMaximumSize),
        ..limits
    }
}

/// Whether these leaders let the deck hold `card` whatever its color identity
/// is, the colors circled on a copy included.
#[must_use]
pub fn takes_any_identity(leaders: &[CardIndex], card: CardIndex) -> bool {
    crate::by_index(card).is_some_and(|def| exempt(&definitions(leaders), def))
}

/// Whether the colors circled on a copy of `card` (Cryptic Spires) fit a deck
/// with these leaders. They are part of its color identity.
#[must_use]
pub fn circles_fit(leaders: &[CardIndex], card: CardIndex, circled: ColorSet) -> bool {
    let allowed = leaders
        .iter()
        .filter_map(|leader| super::identity(*leader))
        .fold(ColorSet::EMPTY, ColorSet::union);
    leaders.is_empty()
        || circled.difference(allowed).is_empty()
        || takes_any_identity(leaders, card)
}

fn exempt(leaders: &[&'static CardDef], card: &CardDef) -> bool {
    rules(leaders).any(|rule| {
        matches!(rule, DeckRule::AnyIdentity(cards)
            if cards.iter().any(|phrase| phrase.names(card)))
    })
}

/// The cards of `main` outside the color identity of `leaders` (CR 903.5c) that
/// no rule of a leader lets in, each once and in index order.
pub(super) fn outside_identity(
    main: &[&'static CardDef],
    leaders: &[&'static CardDef],
) -> Vec<CardIndex> {
    let allowed = leaders.iter().fold(ColorSet::EMPTY, |all, leader| {
        all.union(leader.color_identity)
    });
    let mut outside: Vec<(&CardDef, ColorSet)> = main
        .iter()
        .map(|card| (*card, card.color_identity.difference(allowed)))
        .filter(|(card, more)| !more.is_empty() && !exempt(leaders, card))
        .collect();
    outside.sort_by_key(|(card, _)| card.index);
    outside.dedup_by_key(|(card, _)| card.index);
    for rule in rules(leaders) {
        let DeckRule::OneMoreColor(cards) = rule else {
            continue;
        };
        // One color for the whole deck. Nobody asks which: the one that leaves
        // the fewest cards outside is the choice that makes the deck legal, if
        // one does.
        let fits = |card: &CardDef, more: ColorSet, color: Color| {
            more == ColorSet::from_slice(&[color]) && cards.iter().any(|phrase| phrase.names(card))
        };
        let count = |color| {
            outside
                .iter()
                .filter(|(card, more)| fits(card, *more, color))
                .count()
        };
        let best = Color::ALL
            .into_iter()
            .rev()
            .max_by_key(|color| count(*color));
        if let Some(color) = best {
            outside.retain(|(card, more)| !fits(card, *more, color));
        }
    }
    outside.into_iter().map(|(card, _)| card.index).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards_dsl::{CardPhrase, FaceDef};
    use baylee_core::types::TypeSet;

    /// A card of these types and this color identity, nobody printed.
    fn card(index: u32, types: TypeSet, identity: &[Color]) -> &'static CardDef {
        Box::leak(Box::new(CardDef {
            index: CardIndex::new(index),
            faces: Box::leak(Box::new([FaceDef {
                types,
                castable_from_hand: true,
                ..FaceDef::DEFAULT
            }])),
            color_identity: ColorSet::from_slice(identity),
            ..CardDef::DEFAULT
        }))
    }

    fn leader(deck_rules: &'static [DeckRule]) -> &'static CardDef {
        Box::leak(Box::new(CardDef {
            deck_rules,
            ..*card(1, TypeSet::CREATURE, &[Color::Blue])
        }))
    }

    fn indices(cards: &[CardIndex]) -> Vec<u32> {
        cards.iter().map(|card| card.get()).collect()
    }

    #[test]
    fn a_leader_lets_in_what_it_names_and_nothing_else() {
        let lands = leader(&[DeckRule::AnyIdentity(&[CardPhrase::Types(TypeSet::LAND)])]);
        let deck = [
            card(5, TypeSet::LAND, &[Color::Red, Color::Green]),
            card(4, TypeSet::SORCERY, &[Color::Red]),
            card(4, TypeSet::SORCERY, &[Color::Red]),
            card(3, TypeSet::CREATURE, &[Color::Black]),
            card(2, TypeSet::CREATURE, &[Color::Blue]),
        ];
        assert_eq!(indices(&outside_identity(&deck, &[lands])), [3, 4]);
        assert_eq!(indices(&outside_identity(&deck, &[leader(&[])])), [3, 4, 5]);
    }

    /// "One color of your choice": the deck has one, and a card with two more
    /// colors never fits.
    #[test]
    fn one_more_color_is_one_for_the_whole_deck() {
        let spells = leader(&[DeckRule::OneMoreColor(&[
            CardPhrase::Types(TypeSet::INSTANT),
            CardPhrase::Types(TypeSet::SORCERY),
        ])]);
        let red = |index| card(index, TypeSet::INSTANT, &[Color::Red]);
        let mut deck = vec![
            red(11),
            red(12),
            card(13, TypeSet::SORCERY, &[Color::Red, Color::Blue]),
        ];
        assert_eq!(outside_identity(&deck, &[spells]), []);
        deck.push(card(14, TypeSet::SORCERY, &[Color::White]));
        deck.push(card(15, TypeSet::SORCERY, &[Color::Red, Color::Green]));
        deck.push(card(16, TypeSet::CREATURE, &[Color::Red]));
        assert_eq!(indices(&outside_identity(&deck, &[spells])), [14, 15, 16]);
    }

    #[test]
    fn no_maximum_leaves_the_minimum() {
        let limits = Shape::Commander.limits();
        assert!(led_limits(limits, &[leader(&[])]).exact);
        let free = led_limits(limits, &[leader(&[DeckRule::NoMaximumSize])]);
        assert_eq!(
            free,
            Limits {
                exact: false,
                ..limits
            }
        );
    }
}
