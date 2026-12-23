//! Wooden Stake — {2} — Artifact — Equipment
//! Oracle: Equipped creature gets +1/+0.
//! Oracle: Whenever equipped creature blocks or becomes blocked by a Vampire, destroy that creature. It can't be regenerated.
//! Oracle: Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
//! Set: ISD #237 — Innistrad | Scryfall ID: 7e2825f5-8112-4108-910a-4303b2d57356 | Oracle ID: 1b26dbb7-0ae5-4279-87b6-1b722c30a386
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static VAMPIRE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
]);

card!(
    index = index::WOODEN_STAKE,
    oracle_id = "1b26dbb7-0ae5-4279-87b6-1b722c30a386",
    scryfall_id = "7e2825f5-8112-4108-910a-4303b2d57356",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wooden Stake",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 0)
        ),
        triggered!(
            Trigger::AttachedBlocksOrBecomesBlockedBy(&VAMPIRE),
            &[Effect::destroy_no_regen(TargetSpec::EventObject)]
        ),
        equip!(cost!("{1}")),
    ],
);
