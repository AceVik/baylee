//! Metalworker — {3} — Artifact Creature — Construct
//! Oracle: {T}: Reveal any number of artifact cards in your hand. Add {C}{C} for each card revealed this way.
//! Set: UDS #135 — Urza's Destiny | Scryfall ID: 2050d414-71c7-4c42-a1ff-4c04068ba7f2 | Oracle ID: 9ed9accb-9f0c-40fa-aeea-2d1e1c9d1bd1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::METALWORKER,
    oracle_id = "9ed9accb-9f0c-40fa-aeea-2d1e1c9d1bd1",
    scryfall_id = "2050d414-71c7-4c42-a1ff-4c04068ba7f2",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Metalworker",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::CONSTRUCT],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[mana_ability!(&[
        Effect::RevealFromHand {
            who: PlayerRel::You,
            filter: &Filter::ARTIFACT,
            min: 0,
            max: Amount::Fixed(255),
            if_revealed: &[]
        },
        Effect::mana_dynamic(
            ManaColor::Colorless,
            Amount::Times {
                base: &Amount::ThisWay(ThisWay::Revealed(&Filter::Any)),
                factor: 2
            }
        )
    ]),],
);
