//! Bifurcate as rules revision 0 holds it: the stub, with no ability
//! (completed in revision 1). No record holds a stub, but the training
//! encoding of revision 0 reads every card of the pool, so the copy keeps
//! that encoding as it was. A verbatim copy of the definition from before
//! the fix. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::BIFURCATE,
    oracle_id = "f21ec455-aaf6-4842-aea2-69a7fd99b80f",
    scryfall_id = "dedb483e-b2c6-46c6-b02b-a49599d33521",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Bifurcate",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
