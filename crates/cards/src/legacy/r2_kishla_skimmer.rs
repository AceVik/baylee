//! Kishla Skimmer as rules revision 2 holds it: the definition read from the
//! Card-Forge script before upstream corrected it (Card-Forge bf2e330ee54 to
//! 2e249914d01, full run of 17.12.2026). Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KISHLA_SKIMMER,
    oracle_id = "a3275d80-112b-4839-a014-e44ef48d2e6b",
    scryfall_id = "b5f1acb0-d73e-4814-8158-3645daf5c4cc",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kishla Skimmer",
        mana_cost = mana!("{G}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BIRD, subtypes::creature::SCOUT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::LeavesGraveyard(&Filter::Any),
        &[Effect::draw(1)],
        once_per_turn = true,
        condition = Some(Condition::YourTurn)
    ),],
);
