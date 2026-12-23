//! Jadelight Spelunker — {X}{G} — Creature — Merfolk Scout
//! Oracle: When this creature enters, it explores X times. (To have it explore, reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that creature, then put the card back or put it into your graveyard.)
//! Set: LCI #196 — The Lost Caverns of Ixalan | Scryfall ID: 68e633d3-47e2-48c5-9be3-574ce5023bf7 | Oracle ID: 0a72d6cd-b4a7-4c42-90ba-a14f1733d00e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::JADELIGHT_SPELUNKER,
    oracle_id = "0a72d6cd-b4a7-4c42-90ba-a14f1733d00e",
    scryfall_id = "68e633d3-47e2-48c5-9be3-574ce5023bf7",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jadelight Spelunker",
        mana_cost = mana!("{X}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::SCOUT],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::RepeatEach {
            domain: RepeatDomain::Times(Amount::X),
            effects: &[Effect::Explore {
                target: TargetSpec::ThisObject
            }]
        }]
    ),],
);
