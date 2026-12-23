//! Helm of Kaldra — {3} — Legendary Artifact — Equipment
//! Oracle: Equipped creature has first strike, trample, and haste.
//! Oracle: {1}: If you control Equipment named Helm of Kaldra, Sword of Kaldra, and Shield of Kaldra, create Kaldra, a legendary 4/4 colorless Avatar creature token. Attach those Equipment to it.
//! Oracle: Equip {2}
//! Set: 5DN #131 — Fifth Dawn | Scryfall ID: f76514aa-3cc1-4d5f-ba33-d933a36920a4 | Oracle ID: 38a3c87f-006e-4fc2-8c67-77b5bbb0471f
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const KALDRA_HELM: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::Named("Helm of Kaldra"),
]);

const KALDRA_SWORD: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::Named("Sword of Kaldra"),
]);

const KALDRA_SHIELD: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::Named("Shield of Kaldra"),
]);

static YOUR_KALDRA_EQUIPMENT: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Or(&[KALDRA_HELM, KALDRA_SWORD, KALDRA_SHIELD]),
]);

card!(
    index = index::HELM_OF_KALDRA,
    oracle_id = "38a3c87f-006e-4fc2-8c67-77b5bbb0471f",
    scryfall_id = "f76514aa-3cc1-4d5f-ba33-d933a36920a4",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Helm of Kaldra",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(
                KeywordSet::FIRST_STRIKE
                    .union(KeywordSet::TRAMPLE)
                    .union(KeywordSet::HASTE)
            )
        ),
        activated!(
            cost!("{1}"),
            &[Effect::IfCondition {
                condition: Condition::All(&[
                    Condition::ControlCount(&KALDRA_HELM, 1),
                    Condition::ControlCount(&KALDRA_SWORD, 1),
                    Condition::ControlCount(&KALDRA_SHIELD, 1),
                ]),
                then: &[Effect::CaptureAffected {
                    first: &[Effect::CreateToken {
                        token: &generated_tokens::KALDRA_LEGENDARY_4_4
                    }],
                    then: &[Effect::ForEachRemembered {
                        filter: &Filter::Any,
                        effects: &[Effect::AttachChosen {
                            filter: &YOUR_KALDRA_EQUIPMENT,
                            to: TargetSpec::EventObject,
                            max: Amount::Fixed(255),
                            optional: false
                        }]
                    }]
                }],
                otherwise: &[]
            }]
        ),
        equip!(cost!("{2}")),
    ],
);
