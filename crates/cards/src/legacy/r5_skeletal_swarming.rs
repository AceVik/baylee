//! Skeletal Swarming as rules revision 5 holds it: its target, count or token
//! takes in what the card leaves out, or it does unasked what it may do. Fixed
//! in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SKELETON),
    Filter::ControlledByYou,
    Filter::Another,
]);

card!(
    index = index::SKELETAL_SWARMING,
    oracle_id = "93ab7462-ceef-4bc7-a9fe-8af8ceb78e1c",
    scryfall_id = "3768ac68-0d87-4f99-aa77-2d009df0a567",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Skeletal Swarming",
        mana_cost = mana!("{3}{B}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::SKELETON),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPTByAmount {
                power: Amount::CountOf {
                    filter: &COUNT1,
                    zone: ZoneSel::Battlefield
                },
                toughness: Amount::Fixed(0)
            }
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::SKELETON),
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(KeywordSet::TRAMPLE)
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::SKELETON),
                Filter::ControlledByYou
            ]),
            Modifier::AttacksEachCombat
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::CreateTokenModified {
                token: &generated_tokens::SKELETON_1_1_BLACK,
                amount: Amount::IfCondition {
                    condition: &Condition::AmountAtLeast(Amount::CreaturesDiedThisTurn, 1),
                    then: &Amount::Fixed(2),
                    otherwise: &Amount::Fixed(1)
                },
                tapped: true,
                haste: false
            }]
        ),
    ],
);
