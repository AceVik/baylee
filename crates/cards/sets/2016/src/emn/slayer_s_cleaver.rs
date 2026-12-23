//! Slayer's Cleaver — {3} — Artifact — Equipment
//! Oracle: Equipped creature gets +3/+1 and must be blocked by an Eldrazi if able.
//! Oracle: Equip {4}
//! Set: EMN #198 — Eldritch Moon | Scryfall ID: 9de4a83a-3a0c-4174-ba65-a6e100383b32 | Oracle ID: e51cbdce-017e-4b14-b3a7-2db50ddd8037
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SLAYER_S_CLEAVER,
    oracle_id = "e51cbdce-017e-4b14-b3a7-2db50ddd8037",
    scryfall_id = "9de4a83a-3a0c-4174-ba65-a6e100383b32",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Slayer's Cleaver",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(3, 1)),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::Rule(StaticRule::InCombat(CombatRule::BlockedByOneOf(
                &Filter::HasSubtype(subtypes::creature::ELDRAZI)
            )))
        ),
        equip!("{4}"),
    ],
);
