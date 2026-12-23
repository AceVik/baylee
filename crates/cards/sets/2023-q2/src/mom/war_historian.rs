//! War Historian — {2}{G} — Creature — Human Monk
//! Oracle: Reach
//! Oracle: This creature has indestructible as long as it attacked a battle this turn.
//! Set: MOM #214 — March of the Machine | Scryfall ID: 0007efdf-417d-48a7-b119-3a2fda3e1158 | Oracle ID: 2676d0c3-0a24-4e93-ae80-8f3fe03da483
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WAR_HISTORIAN,
    oracle_id = "2676d0c3-0a24-4e93-ae80-8f3fe03da483",
    scryfall_id = "0007efdf-417d-48a7-b119-3a2fda3e1158",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::REACH,
    faces = &[face!(
        name = "War Historian",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::MONK],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::This,
            Filter::Did(Deed::Attacked(DefenderIs::Battle), Since::ThisTurn),
        ]),
        Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE)
    ),],
);
