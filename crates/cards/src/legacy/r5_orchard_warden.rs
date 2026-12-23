//! Orchard Warden as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::TREEFOLK),
    Filter::ControlledByYou,
    Filter::Another,
]);

card!(
    index = index::ORCHARD_WARDEN,
    oracle_id = "8afc6147-80b4-4296-a5aa-ce892cefb1a7",
    scryfall_id = "7a4e2c5c-26ad-4b13-934b-e545038b6729",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Orchard Warden",
        mana_cost = mana!("{4}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::TREEFOLK, subtypes::creature::SHAMAN],
        power = Some(4),
        toughness = Some(6),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::MayDo {
            effects: &[Effect::GainLife {
                amount: Amount::EventLastToughness
            }]
        }]
    ),],
);
