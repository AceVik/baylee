//! Heirloom Blade — {3} — Artifact — Equipment
//! Oracle: Equipped creature gets +3/+1.
//! Oracle: Whenever equipped creature dies, you may reveal cards from the top of your library until you reveal a creature card that shares a creature type with it. Put that card into your hand and the rest on the bottom of your library in a random order.
//! Oracle: Equip {1}
//! Set: LCC #303 — The Lost Caverns of Ixalan Commander | Scryfall ID: 49fe8b13-3f83-4a35-aa2d-2292b96f3d3e | Oracle ID: 7c3a8766-e440-48c5-a561-197490efdba5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static KIN: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Shares(Shared::CreatureType, SharedWith::Reference),
]);

card!(
    index = index::HEIRLOOM_BLADE,
    oracle_id = "7c3a8766-e440-48c5-a561-197490efdba5",
    scryfall_id = "49fe8b13-3f83-4a35-aa2d-2292b96f3d3e",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Heirloom Blade",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{1}")),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(3, 1)
        ),
        triggered!(
            Trigger::Dies(&Filter::AttachedToBySource),
            &[Effect::MayDo {
                effects: &[Effect::RevealUntil {
                    filter: &KIN,
                    found: SearchDest::Hand
                }]
            }]
        ),
    ],
);
