//! Mana Maze — {1}{U} — Enchantment
//! Oracle: Players can't cast spells that share a color with the spell most recently cast this turn.
//! Set: INV #59 — Invasion | Scryfall ID: 0d62cc17-8fa3-495c-a098-ffbbec89fa53 | Oracle ID: 5b6f9d55-eae8-48fd-a1d1-d56939adaf3a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static LIKE_THE_LAST: Filter = Filter::Shares(Shared::Color, SharedWith::LastSpellThisTurn);

card!(
    index = index::MANA_MAZE,
    oracle_id = "5b6f9d55-eae8-48fd-a1d1-d56939adaf3a",
    scryfall_id = "0d62cc17-8fa3-495c-a098-ffbbec89fa53",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mana Maze",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[static_ability!(
        Filter::Any,
        Modifier::PlayersCantCast {
            who: PlayerRel::EachPlayer,
            filter: &LIKE_THE_LAST
        }
    ),],
);
