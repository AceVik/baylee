//! Carrion Cruiser — {2}{B} — Artifact — Vehicle
//! Oracle: When this Vehicle enters, mill two cards. Then return a creature or Vehicle card from your graveyard to your hand. (To mill two cards, put the top two cards of your library into your graveyard.)
//! Oracle: Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
//! Set: DFT #78 — Aetherdrift | Scryfall ID: dc00fdee-3d24-4360-a4d2-ffd3c08a462d | Oracle ID: 98a61659-9882-417c-9c16-16ebb26f9037
// IMPLEMENTED — hand-authored: the card script makes the return optional, the
// printed card does not.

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
    coverage = Coverage::Implemented,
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
                    optional: false
                }
            ]
        ),
    ],
);
