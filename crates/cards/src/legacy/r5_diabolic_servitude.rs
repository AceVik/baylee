//! Diabolic Servitude as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

// Held back: Unsafe rule approximation found in Argon PR 394: missing printed cost, restriction, drawback, choice or target/zone semantics; the concrete finding for this card is recorded in docs/history/2026-10-23-argon-review.md.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DIABOLIC_SERVITUDE,
    oracle_id = "e275cbfb-3d25-4189-84f0-3162eadc7d65",
    scryfall_id = "0cb1e0c9-9041-44cd-9e96-87cf14c67068",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Diabolic Servitude",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
