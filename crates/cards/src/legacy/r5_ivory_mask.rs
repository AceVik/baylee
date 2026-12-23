//! Ivory Mask as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::IVORY_MASK,
    oracle_id = "028bc726-0e86-4c53-9648-625153ae4b01",
    scryfall_id = "b02422f7-728b-481b-9eb1-34d17c696ce6",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Ivory Mask",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
