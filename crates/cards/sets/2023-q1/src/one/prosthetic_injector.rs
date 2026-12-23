//! Prosthetic Injector — {1} — Artifact — Equipment
//! Oracle: Equipped creature gets +0/+2 and has toxic 1. (Players dealt combat damage by equipped creature also get a poison counter.)
//! Oracle: Equip {1}
//! Set: ONE #239 — Phyrexia: All Will Be One | Scryfall ID: 75a1beec-bafe-4243-b91e-040a88fb0e95 | Oracle ID: 8026533d-c0e7-48b7-9e1a-9a370899aa57
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PROSTHETIC_INJECTOR,
    oracle_id = "8026533d-c0e7-48b7-9e1a-9a370899aa57",
    scryfall_id = "75a1beec-bafe-4243-b91e-040a88fb0e95",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Prosthetic Injector",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(0, 2)),
        static_ability!(Filter::AttachedToBySource, Modifier::GrantToxic(1)),
        equip!("{1}"),
    ],
);
