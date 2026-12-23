//! Pulse of Llanowar as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PULSE_OF_LLANOWAR,
    oracle_id = "dd1ef824-4e61-4dee-a8f0-9cf459008f2c",
    scryfall_id = "db09afe5-5f01-4f77-a239-12d7a6e59024",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Pulse of Llanowar",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
