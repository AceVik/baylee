//! Ghostfire Blade — {1} — Artifact — Equipment
//! Oracle: Equipped creature gets +2/+2.
//! Oracle: Equip {3}
//! Oracle: This Equipment's equip ability costs {2} less to activate if it targets a colorless creature.
//! Set: KTK #220 — Khans of Tarkir | Scryfall ID: 711145d8-5178-4fdc-8494-4ab680f55b1a | Oracle ID: 093b1d8d-c836-4e9b-855b-4020361aa6ac
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::EQUIP_TARGET;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GHOSTFIRE_BLADE,
    oracle_id = "093b1d8d-c836-4e9b-855b-4020361aa6ac",
    scryfall_id = "711145d8-5178-4fdc-8494-4ab680f55b1a",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ghostfire Blade",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        activated!(
            cost!("{3}"),
            &[Effect::AttachSelf {
                target: EQUIP_TARGET
            }],
            target = Some(EQUIP_TARGET),
            timing = ActivationTiming::SorcerySpeed,
            cost_reduction = Some(CostReduction::IfTargetsMatch {
                filter: &Filter::IsColorless,
                min_count: 1,
                amount: 2
            })
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(2, 2)
        ),
    ],
);
