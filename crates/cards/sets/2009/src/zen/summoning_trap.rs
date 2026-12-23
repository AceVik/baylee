//! Summoning Trap — {4}{G}{G} — Instant — Trap
//! Oracle: If a creature spell you cast this turn was countered by a spell or ability an opponent controlled, you may pay {0} rather than pay this spell's mana cost.
//! Oracle: Look at the top seven cards of your library. You may put a creature card from among them onto the battlefield. Put the rest on the bottom of your library in any order.
//! Set: MM3 #139 — Modern Masters 2017 | Scryfall ID: 55b71fb4-27ea-4846-87e4-efd2190faf36 | Oracle ID: 2faa8dc1-0370-458c-9aef-44f81a9b5cd5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SUMMONING_TRAP,
    oracle_id = "2faa8dc1-0370-458c-9aef-44f81a9b5cd5",
    scryfall_id = "55b71fb4-27ea-4846-87e4-efd2190faf36",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Summoning Trap",
        mana_cost = mana!("{4}{G}{G}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::TRAP],
        alternative_costs = &[AlternativeCost {
            cost: cost!("{0}"),
            condition: AltCondition::If(&Condition::AmountAtLeast(
                Amount::TimesDoneThisTurn(
                    PlayerRel::You,
                    &[TurnDeed::CreatureSpellCounteredByOpponent]
                ),
                1
            ))
        }],
    ),],
    abilities = &[spell!(&[Effect::LookAtTopFind {
        found: Find::BATTLEFIELD,
        count: 7,
        filter: &Filter::CREATURE,
        random: false
    }]),],
);
