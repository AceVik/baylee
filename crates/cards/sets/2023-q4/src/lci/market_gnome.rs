//! Market Gnome — {W} — Artifact Creature — Gnome
//! Oracle: When this creature dies, you gain 1 life and draw a card.
//! Oracle: When this creature is exiled from the battlefield while you're activating a craft ability, you gain 1 life and draw a card.
//! Set: LCI #22 — The Lost Caverns of Ixalan | Scryfall ID: 36dafcd6-ce4e-4a27-bd8c-fa1a3bffc99e | Oracle ID: 12fa17b2-158e-4d53-897f-81111f912b00
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MARKET_GNOME,
    oracle_id = "12fa17b2-158e-4d53-897f-81111f912b00",
    scryfall_id = "36dafcd6-ce4e-4a27-bd8c-fa1a3bffc99e",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Market Gnome",
        mana_cost = mana!("{W}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::GNOME],
        power = Some(0),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::gain_life(1), Effect::draw(1)]
        ),
        triggered!(
            Trigger::ExiledToCraft(&Filter::This),
            &[Effect::gain_life(1), Effect::draw(1)]
        ),
    ],
);
