//! Red Guardian, Super-Soldier as rules revision 8 holds it: The creature
//! received damage this turn instead of dealing it. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByOpponent,
    Filter::DealtDamageThisTurn,
]);

card!(
    index = index::RED_GUARDIAN_SUPER_SOLDIER,
    oracle_id = "e85567e8-1102-4d44-a15b-d5f1fdef8465",
    scryfall_id = "c08f8163-319a-4a31-b15a-93974cacd5b7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Red Guardian, Super-Soldier",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::SOLDIER,
            subtypes::creature::VILLAIN
        ],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::destroy(TargetSpec::Object(&TARGET1))],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
