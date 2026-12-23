//! Martyr's Bond — {4}{W}{W} — Enchantment
//! Oracle: Whenever this enchantment or another nonland permanent you control is put into a graveyard from the battlefield, each opponent sacrifices a permanent of their choice that shares a card type with it.
//! Set: CMD #19 — Commander 2011 | Scryfall ID: 2ff99e85-bfb7-4c8c-a8e1-3b0618ffe479 | Oracle ID: 7de8ffa5-f6e5-4987-b3f8-6d6fc83f8fa8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "This enchantment or another nonland permanent you control."
static OURS: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[Filter::NONLAND, Filter::ControlledByYou]),
]);
static OF_ITS_TYPE: Filter = Filter::Shares(Shared::CardType, SharedWith::Reference);

card!(
    index = index::MARTYR_S_BOND,
    oracle_id = "7de8ffa5-f6e5-4987-b3f8-6d6fc83f8fa8",
    scryfall_id = "2ff99e85-bfb7-4c8c-a8e1-3b0618ffe479",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Martyr's Bond",
        mana_cost = mana!("{4}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&OURS),
        &[Effect::SacrificeFilter {
            who: PlayerRel::EachOpponent,
            filter: &OF_ITS_TYPE
        }]
    ),],
);
