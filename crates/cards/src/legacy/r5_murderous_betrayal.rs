//! Murderous Betrayal as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MURDEROUS_BETRAYAL,
    oracle_id = "a2fe1e2b-b621-4406-b5e0-f2eebd12c2ba",
    scryfall_id = "0063ed19-494b-4199-9120-d479bfcb625a",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Murderous Betrayal",
        mana_cost = mana!("{B}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
