//! What a commander lets its own deck hold that the format would refuse
//! ("Rulebreaker").
//!
//! A sentence about building a deck and no ability in a game: it works while the
//! card leads the deck (CR 101.1, 903.5), and `baylee_cards::formats` is its one
//! reader. [`crate::CopyLimit`] is the same kind of fact about the card itself.

use crate::{CardDef, KeywordSet};
use baylee_core::ids::SubtypeId;
use baylee_core::types::{SupertypeSet, TypeSet};

/// One thing a deck with this commander can do.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DeckRule {
    /// "A deck with this commander can have [these] cards of any color
    /// identity": each of them is outside the rule of CR 903.5c.
    AnyIdentity(&'static [CardPhrase]),
    /// "The color identity of [these] cards in your deck can include one color
    /// of your choice not in your commander's color identity": one color for the
    /// whole deck, not one for each card.
    OneMoreColor(&'static [CardPhrase]),
    /// "A deck with this commander has no maximum deck size." The hundred cards
    /// are its minimum still (CR 903.5a).
    NoMaximumSize,
}

/// Cards as such a sentence names them, read as a card is outside a game: its
/// front face, or both halves of a split card together (CR 709.4, 712.8a).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum CardPhrase {
    /// Cards with every one of these types: "artifact creature cards".
    Types(TypeSet),
    /// "Basic land cards".
    BasicLand,
    /// "Angel cards", a changeling among them (CR 702.73a).
    Subtype(SubtypeId),
    /// "Creature cards with mana value 7 or greater".
    TypesFromManaValue(TypeSet, u8),
}

impl CardPhrase {
    /// Whether `card` is one of these.
    #[must_use]
    pub fn names(self, card: &CardDef) -> bool {
        let halves = if card.is_split_spell_card() {
            card.faces
        } else {
            &card.faces[..card.faces.len().min(1)]
        };
        let types = halves
            .iter()
            .fold(TypeSet::EMPTY, |all, half| all.union(half.types));
        // `TypeSet::contains` asks for any of them; a phrase asks for all.
        let has = |wanted: TypeSet| types.intersection(wanted) == wanted;
        match self {
            Self::Types(wanted) => has(wanted),
            Self::BasicLand => {
                has(TypeSet::LAND)
                    && halves
                        .iter()
                        .any(|half| half.supertypes.contains(SupertypeSet::BASIC))
            }
            Self::Subtype(wanted) => {
                halves.iter().any(|half| half.subtypes.contains(&wanted))
                    || (baylee_core::generated::subtypes::kind(wanted)
                        == Some(baylee_core::types::SubtypeKind::Creature)
                        && card.keywords_for_face(0).contains(KeywordSet::CHANGELING))
            }
            Self::TypesFromManaValue(wanted, least) => {
                let value: u32 = halves.iter().map(|half| half.mana_cost.cmc()).sum();
                has(wanted) && value >= u32::from(least)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FaceDef;
    use baylee_core::generated::subtypes::{artifact, creature};
    use baylee_core::mana::ManaCost;

    /// Written as a card file writes them.
    static RULES: &[DeckRule] = &[
        DeckRule::AnyIdentity(&[
            CardPhrase::Types(TypeSet::ARTIFACT.union(TypeSet::CREATURE)),
            CardPhrase::Subtype(artifact::EQUIPMENT),
            CardPhrase::BasicLand,
        ]),
        DeckRule::NoMaximumSize,
    ];

    fn card(types: TypeSet, cost: &'static str) -> FaceDef {
        FaceDef {
            types,
            mana_cost: ManaCost::parse(cost),
            castable_from_hand: true,
            ..FaceDef::DEFAULT
        }
    }

    fn with<const N: usize>(faces: [FaceDef; N]) -> CardDef {
        CardDef {
            faces: Box::leak(Box::new(faces)),
            ..CardDef::DEFAULT
        }
    }

    #[test]
    fn a_phrase_names_cards_by_every_word_of_it() {
        let DeckRule::AnyIdentity(cards) = RULES[0] else {
            panic!("the first rule names cards")
        };
        let named = |card: &CardDef| cards.iter().any(|phrase| phrase.names(card));
        let golem = with([card(TypeSet::ARTIFACT.union(TypeSet::CREATURE), "{3}")]);
        let sword = with([FaceDef {
            subtypes: &[artifact::EQUIPMENT],
            ..card(TypeSet::ARTIFACT, "{2}")
        }]);
        let plains = with([FaceDef {
            supertypes: SupertypeSet::BASIC,
            ..card(TypeSet::LAND, "")
        }]);
        assert!(named(&golem) && named(&sword) && named(&plains));
        for other in [TypeSet::ARTIFACT, TypeSet::CREATURE, TypeSet::LAND] {
            assert!(!named(&with([card(other, "")])), "{other:?}");
        }
    }

    #[test]
    fn a_changeling_is_of_every_creature_type_and_of_no_other() {
        let shapeshifter = CardDef {
            keywords: KeywordSet::CHANGELING,
            ..with([card(TypeSet::CREATURE, "{1}")])
        };
        assert!(CardPhrase::Subtype(creature::ANGEL).names(&shapeshifter));
        assert!(!CardPhrase::Subtype(artifact::EQUIPMENT).names(&shapeshifter));
    }

    /// A back face says nothing outside a game, and the halves of a split card
    /// add up.
    #[test]
    fn only_the_front_counts_and_a_split_card_is_both_halves() {
        let big = CardPhrase::TypesFromManaValue(TypeSet::CREATURE, 7);
        let (small, large) = (
            || card(TypeSet::CREATURE, "{2}"),
            || card(TypeSet::CREATURE, "{7}"),
        );
        assert!(big.names(&with([large()])) && !big.names(&with([small()])));
        let transforming = FaceDef {
            castable_from_hand: false,
            ..large()
        };
        assert!(!big.names(&with([small(), transforming])));
        let halves = with([card(TypeSet::INSTANT, "{4}"), card(TypeSet::SORCERY, "{3}")]);
        assert!(CardPhrase::TypesFromManaValue(TypeSet::SORCERY, 7).names(&halves));
        assert!(!CardPhrase::TypesFromManaValue(TypeSet::SORCERY, 8).names(&halves));
    }
}
