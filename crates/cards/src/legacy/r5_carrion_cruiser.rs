//! Carrion Cruiser as rules revision 5 holds it: the card could be left in the
//! graveyard. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy
//! of the definition from before the fix, so a record from before it replays
//! with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRAVE_CHOICE1: Filter = Filter::Or(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
]);

card!(
    index = index::CARRION_CRUISER,
    oracle_id = "98a61659-9882-417c-9c16-16ebb26f9037",
    scryfall_id = "dc00fdee-3d24-4360-a4d2-ffd3c08a462d",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Carrion Cruiser",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[
        crew!(1),
        triggered!(
            Trigger::ETB,
            &[
                Effect::Mill {
                    amount: Amount::Fixed(2),
                    target: PlayerRel::You
                },
                Effect::ChooseFromYourGraveyard {
                    filter: &GRAVE_CHOICE1,
                    destination: SearchDest::Hand,
                    tapped: false,
                    optional: true
                }
            ]
        ),
    ],
);
