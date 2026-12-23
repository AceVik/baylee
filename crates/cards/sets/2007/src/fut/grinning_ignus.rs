//! Grinning Ignus — {2}{R} — Creature — Elemental
//! Oracle: {R}, Return this creature to its owner's hand: Add {C}{C}{R}. Activate only as a sorcery.
//! Set: STX #104 — Strixhaven: School of Mages | Scryfall ID: cfa04897-6438-45e5-a10b-2e8afaf2b9eb | Oracle ID: eca27964-accc-46cc-8aff-a06183e61e9c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GRINNING_IGNUS,
    oracle_id = "eca27964-accc-46cc-8aff-a06183e61e9c",
    scryfall_id = "cfa04897-6438-45e5-a10b-2e8afaf2b9eb",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Grinning Ignus",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[mana_ability!(
        cost!("{R}", ReturnSelfToHand),
        &[
            Effect::mana(ManaColor::Colorless, 2),
            Effect::mana(ManaColor::Red, 1)
        ],
        timing = ActivationTiming::SorcerySpeed
    ),],
);
