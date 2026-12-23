//! Zenith Chronicler — {2} — Artifact Creature — Phyrexian Construct
//! Oracle: Whenever a player casts their first multicolored spell each turn, each other player draws a card.
//! Set: ONE #246 — Phyrexia: All Will Be One | Scryfall ID: 1431fe83-7dc7-4c40-8d66-6525560e4323 | Oracle ID: 9fed6494-3bdd-4bc6-901f-da5fb623b152
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// More than one color (CR 105.2b).
static MULTICOLORED: Filter = Filter::And(&[
    Filter::Not(&Filter::IsColorless),
    Filter::Not(&Filter::Monocolored),
]);

static FIRST_OF_THE_TURN: Filter = Filter::And(&[
    MULTICOLORED,
    Filter::FirstMatchingSpellThisTurn(&MULTICOLORED),
]);

card!(
    index = index::ZENITH_CHRONICLER,
    oracle_id = "9fed6494-3bdd-4bc6-901f-da5fb623b152",
    scryfall_id = "1431fe83-7dc7-4c40-8d66-6525560e4323",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Zenith Chronicler",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::CONSTRUCT],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&FIRST_OF_THE_TURN),
        &[Effect::DrawCardsFor {
            amount: Amount::Fixed(1),
            who: PlayerRel::OtherThan(Whose::EventPlayer),
        }]
    ),],
);
