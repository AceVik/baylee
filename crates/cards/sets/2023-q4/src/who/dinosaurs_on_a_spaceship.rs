//! Dinosaurs on a Spaceship — {4}{R}{W} — Creature — Dinosaur
//! Oracle: Vigilance, trample
//! Oracle: Other Dinosaurs you control get +1/+1 and have vigilance and trample.
//! Oracle: Suspend 4—{3}{R}{W}
//! Oracle: Whenever a time counter is removed from this card while it's exiled, create a 2/2 red and white Dinosaur creature token with flying and haste.
//! Set: WHO #122 — Doctor Who | Scryfall ID: 816242c4-54ec-4f49-8f77-b3dbf1576247 | Oracle ID: e3b4314b-e7a2-449a-af5a-817c8260adf1
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_OTHER_DINOSAURS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::DINOSAURS_ON_A_SPACESHIP,
    oracle_id = "e3b4314b-e7a2-449a-af5a-817c8260adf1",
    scryfall_id = "816242c4-54ec-4f49-8f77-b3dbf1576247",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    keywords = KeywordSet::VIGILANCE.union(KeywordSet::TRAMPLE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dinosaurs on a Spaceship",
        mana_cost = mana!("{4}{R}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(7),
        toughness = Some(7),
    ),],
    abilities = &[
        static_ability!(YOUR_OTHER_DINOSAURS, Modifier::ModifyPT(1, 1)),
        static_ability!(
            YOUR_OTHER_DINOSAURS,
            Modifier::AddKeyword(KeywordSet::VIGILANCE.union(KeywordSet::TRAMPLE))
        ),
        AbilityDef::Suspend {
            counters: 4,
            cost: mana!("{3}{R}{W}")
        },
        triggered!(
            Trigger::TimeCounterRemoved(None),
            &[Effect::CreateToken {
                token: &generated_tokens::DINOSAUR_2_2_RED_WHITE_FLYING_HASTE
            }],
            zone = TriggerZone::Exile
        ),
    ],
);
