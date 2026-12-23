//! Barrow-Blade — {1} — Artifact — Equipment
//! Oracle: Equipped creature gets +1/+1.
//! Oracle: Whenever equipped creature blocks or becomes blocked by a creature, that creature loses all abilities until end of turn.
//! Oracle: Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
//! Set: LTR #237 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: f0eb7284-78a5-4b5e-8f6d-6be540e0bef8 | Oracle ID: 867c5592-50d5-420c-ac71-50014bc390eb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BARROW_BLADE,
    oracle_id = "867c5592-50d5-420c-ac71-50014bc390eb",
    scryfall_id = "f0eb7284-78a5-4b5e-8f6d-6be540e0bef8",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Barrow-Blade",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{1}")),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::AttachedBlocksOrBecomesBlockedBy(&Filter::CREATURE),
            &[Effect::ModifyEvent {
                modifier: Modifier::LoseAllAbilities,
                duration: Duration::UntilEndOfTurn
            }]
        ),
    ],
);
