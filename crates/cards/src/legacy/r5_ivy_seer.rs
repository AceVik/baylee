//! Ivy Seer as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::IVY_SEER,
    oracle_id = "f61591d5-0f2a-48cd-a091-863d2e93e019",
    scryfall_id = "018ad11c-1351-4eff-94ac-3926037d7247",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "variable-count hand reveal (reveal any number of green cards from your hand and scale X by the number revealed) is unsupported; plays as a 1/1 Elf Wizard body"
    ),
    faces = &[face!(
        name = "Ivy Seer",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
);
