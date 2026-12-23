//! Foot Chopper — {1}{B} — Artifact — Equipment
//! Oracle: When this Equipment enters, create a 1/1 black Ninja creature token, then attach this Equipment to it.
//! Oracle: Equipped creature has flying.
//! Oracle: Whenever equipped creature deals combat damage to a player, you may sacrifice it. If you do, draw cards equal to its power.
//! Oracle: Equip {2}
//! Set: TMC #17 — Teenage Mutant Ninja Turtles Eternal | Scryfall ID: f43fa5c7-51e6-4824-95f8-837ccc77a6ce | Oracle ID: 1eed017a-342a-47a8-9395-890ef0bd1eb2
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FOOT_CHOPPER,
    oracle_id = "1eed017a-342a-47a8-9395-890ef0bd1eb2",
    scryfall_id = "f43fa5c7-51e6-4824-95f8-837ccc77a6ce",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Foot Chopper",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT]
    )],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateTokenThenAttachSelf {
                token: &generated_tokens::NINJA_1_1_BLACK
            }]
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::FLYING)
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::AttachedToBySource),
            &[Effect::IfEventObjectMatches {
                filter: &Filter::ControlledByYou,
                then: &[Effect::MayDo {
                    effects: &[
                        Effect::SacrificeEvent,
                        Effect::DrawCards {
                            amount: Amount::SacrificedPower
                        }
                    ]
                }]
            }]
        ),
        equip!(cost!("{2}"))
    ],
);
