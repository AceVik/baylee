//! Dream Halls — {3}{U}{U} — Enchantment
//! Oracle: Rather than pay the mana cost for a spell, its controller may discard a card that shares a color with that spell.
//! Set: TPR #46 — Tempest Remastered | Scryfall ID: 2c6606d1-619f-4cc9-8d5b-771c4b4d9615 | Oracle ID: d901e17f-a5f4-49d9-8a6d-ab771949af24
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "A spell": every player's.
static A_SPELL: Filter = Filter::InZone(ZoneRef::Stack);

card!(
    index = index::DREAM_HALLS,
    oracle_id = "d901e17f-a5f4-49d9-8a6d-ab771949af24",
    scryfall_id = "2c6606d1-619f-4cc9-8d5b-771c4b4d9615",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dream Halls",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[static_ability!(
        A_SPELL,
        Modifier::GrantAlternativeCost(cost!(Discard(&Filter::SharesColorWithSource)))
    ),],
);
