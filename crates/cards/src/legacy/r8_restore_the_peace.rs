//! Restore the Peace as rules revision 8 holds it: The creature received damage
//! this turn instead of dealing it. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static BOUNCE_ALL1: Filter = Filter::And(&[Filter::CREATURE, Filter::DealtDamageThisTurn]);

card!(
    index = index::RESTORE_THE_PEACE,
    oracle_id = "aeca0661-8b71-4085-81e9-bb0884fc9831",
    scryfall_id = "105902f6-99d0-4bee-9dfd-87a92ac04d91",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Restore the Peace",
        mana_cost = mana!("{1}{W}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[Effect::ReturnAllToHand {
        filter: &BOUNCE_ALL1,
        opponents_only: false
    }]),],
);
