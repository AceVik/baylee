//! Poxwalkers as rules revision 9 holds it: a card cast from another player's
//! hand counts as cast from "your hand". Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::POXWALKERS,
    oracle_id = "e4275202-4960-4cde-b941-27be8163ad6e",
    scryfall_id = "ca79cd21-daaa-4a1c-bab5-cc4c783994ae",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::DEATHTOUCH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Poxwalkers",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&TRIGGER1),
        &[Effect::ReturnSourceFromGraveyard {
            face: None,
            tapped: true,
            owner_control: false,
            counters: None
        }],
        zone = TriggerZone::Graveyard
    ),],
);
