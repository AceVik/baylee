//! Clamavus as rules revision 0 plays it: each creature you control gets
//! +1/+1 for each +1/+1 counter on Clamavus, not on itself (fixed in
//! revision 1). A verbatim copy of the definition from before the fix, so a
//! record from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CLAMAVUS,
    oracle_id = "d772b16b-31db-48aa-8bb6-da32f45eebe4",
    scryfall_id = "127e9c03-f8de-497e-b94d-d6c484cab7fd",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Clamavus",
        mana_cost = mana!("{4}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::TYRANID,
            subtypes::creature::ARTIFICER
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::ModifyPTByCount(PtCount::CountersOnThis(CounterKind::P1P1))
    ),],
);
