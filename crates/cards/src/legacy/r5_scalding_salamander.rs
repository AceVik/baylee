//! Scalding Salamander as rules revision 5 holds it: played in part, with a
//! printed sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SCALDING_SALAMANDER,
    oracle_id = "fcca3c9d-a2b6-4f29-b43c-2f061074a332",
    scryfall_id = "5a0e9433-88d7-4bfc-99a0-ff47807fd594",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Partial(
        "A damage sweep limited to the exact attacking creature's defending player is unsupported; the attack trigger is omitted."
    ),
    faces = &[face!(
        name = "Scalding Salamander",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SALAMANDER],
        power = Some(2),
        toughness = Some(1),
    ),],
    // NOT SUPPORTED: A damage sweep limited to the exact attacking creature's defending player is unsupported; the attack trigger is omitted.
    abilities = &[],
);
