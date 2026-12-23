//! Brass Knuckles — {4} — Artifact — Equipment
//! Oracle: When you cast this spell, copy it. (The copy becomes a token.)
//! Oracle: Equipped creature has double strike as long as two or more Equipment are attached to it.
//! Oracle: Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
//! Set: CMM #372 — Commander Masters | Scryfall ID: 63f4448c-a946-45a3-9bce-0d82105e7cc1 | Oracle ID: 5a8630a8-804e-4789-b9a3-96d9ede5e188
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static WORN_WITH_THIS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::AttachedTo(&Filter::AttachedToBySource),
]);

card!(
    index = index::BRASS_KNUCKLES,
    oracle_id = "5a8630a8-804e-4789-b9a3-96d9ede5e188",
    scryfall_id = "63f4448c-a946-45a3-9bce-0d82105e7cc1",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Brass Knuckles",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&Filter::This),
            &[Effect::CopySpellOrAbility {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                may_choose_new_targets: false
            }]
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::DOUBLE_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &WORN_WITH_THIS,
                    zone: ZoneSel::Battlefield
                },
                2
            ))
        ),
        equip!(cost!("{1}")),
    ],
);
