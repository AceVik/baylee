//! Grifter's Blade — {3} — Artifact — Equipment
//! Oracle: Flash
//! Oracle: As this Equipment enters, choose a creature you control it could be attached to. If you do, it enters attached to that creature.
//! Oracle: Equipped creature gets +1/+1.
//! Oracle: Equip {1}
//! Set: RAV #263 — Ravnica: City of Guilds | Scryfall ID: 7c411784-fe96-42c0-baaa-36616d2be0b3 | Oracle ID: fe8b7835-a9b2-4a8d-964a-471430f1d143
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GRIFTER_S_BLADE,
    oracle_id = "fe8b7835-a9b2-4a8d-964a-471430f1d143",
    scryfall_id = "7c411784-fe96-42c0-baaa-36616d2be0b3",
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLASH,
    faces = &[face!(
        name = "Grifter's Blade",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 1)
        ),
        equip!(cost!("{1}")),
    ],
);
