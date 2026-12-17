//! Mesmeric Fiend as rules revision 2 holds it: the stub, with no ability. The
//! reader reads the card in full since the full run of 17.12.2026. Fixed in
//! revision 3 (`COMPAT(rules_revision 3)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MESMERIC_FIEND,
    oracle_id = "fb46b300-8a39-40d2-8bc7-31b90c822e22",
    scryfall_id = "864930ce-7c56-4ad2-9b90-57b10e5a0842",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Mesmeric Fiend",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::NIGHTMARE, subtypes::creature::HORROR],
        power = Some(1),
        toughness = Some(1),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
