//! Demigod of Revenge — {B/R}{B/R}{B/R}{B/R}{B/R} — Creature — Spirit Avatar
//! Oracle: When you cast this spell, return all cards named Demigod of Revenge from your graveyard to the battlefield.
//! Oracle: Flying, haste
//! Set: MMA #187 — Modern Masters | Scryfall ID: 7a62b9ea-18ea-4fbc-8e4d-0bacb4e4c47e | Oracle ID: 602ce676-380d-4c3c-b97a-9234ccdc2904
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DEMIGOD_OF_REVENGE,
    oracle_id = "602ce676-380d-4c3c-b97a-9234ccdc2904",
    scryfall_id = "7a62b9ea-18ea-4fbc-8e4d-0bacb4e4c47e",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING.union(KeywordSet::HASTE),
    faces = &[face!(
        name = "Demigod of Revenge",
        mana_cost = mana!("{B/R}{B/R}{B/R}{B/R}{B/R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT, subtypes::creature::AVATAR],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&Filter::This),
        &[Effect::YourGraveyardToBattlefield {
            filter: &Filter::Named("Demigod of Revenge"),
            tapped: false
        }]
    ),],
);
