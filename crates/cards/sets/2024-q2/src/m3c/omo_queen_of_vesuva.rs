//! Omo, Queen of Vesuva — {2}{G/U} — Legendary Creature — Shapeshifter Noble
//! Oracle: Whenever Omo enters or attacks, put an everything counter on each of up to one target land and up to one target creature.
//! Oracle: Each land with an everything counter on it is every land type in addition to its other types.
//! Oracle: Each nonland creature with an everything counter on it is every creature type.
//! Set: M3C #2 — Modern Horizons 3 Commander | Scryfall ID: e5d1c814-4c22-4917-95ae-dffaf491db32 | Oracle ID: 021b91ea-18d8-4b50-97da-dd003380cd68
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::OMO_QUEEN_OF_VESUVA,
    oracle_id = "021b91ea-18d8-4b50-97da-dd003380cd68",
    scryfall_id = "e5d1c814-4c22-4917-95ae-dffaf491db32",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Omo, Queen of Vesuva",
        mana_cost = mana!("{2}{G/U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SHAPESHIFTER, subtypes::creature::NOBLE],
        power = Some(1),
        toughness = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::AnyOf(&[Trigger::ETB, Trigger::Attacks(&Filter::This)]),
            // A land creature chosen for both gets one counter.
            &[Effect::WithAllTargets(&[Effect::AddCounter {
                kind: counters::EVERYTHING,
                amount: Amount::Fixed(1)
            }])],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::LAND))),
            second_targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        static_ability!(
            Filter::And(&[Filter::LAND, Filter::HasCounter(counters::EVERYTHING)]),
            Modifier::AllLandTypes
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::NONLAND,
                Filter::HasCounter(counters::EVERYTHING)
            ]),
            Modifier::AllCreatureTypes
        ),
    ],
);
