//! Commander's Plate — {1} — Artifact — Equipment
//! Oracle: Equipped creature gets +3/+3 and has protection from each color that's not in your commander's color identity.
//! Oracle: Equip commander {3}
//! Oracle: Equip {5}
//! Set: CMR #305 — Commander Legends | Scryfall ID: 19992dbd-7a6a-43d3-b1db-01716b2eed27 | Oracle ID: cae166de-e681-40a0-83a8-3c17cf40e2fc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BEARER: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::IsCommander]);

card!(
    index = index::COMMANDER_S_PLATE,
    oracle_id = "cae166de-e681-40a0-83a8-3c17cf40e2fc",
    scryfall_id = "19992dbd-7a6a-43d3-b1db-01716b2eed27",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Commander's Plate",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(3, 3)),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::ProtectionBy(ProtectionBy::OutsideCommanderIdentity)
        ),
        activated!(
            cost!("{3}"),
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&BEARER)
            }],
            timing = ActivationTiming::SorcerySpeed,
            target = Some(TargetSpec::Object(&BEARER))
        ),
        equip!("{5}"),
    ],
);
