//! Corpses of the Lost before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CORPSES_OF_THE_LOST,
    oracle_id = "78bac92f-333f-4c43-bccf-03c3772ee99b",
    scryfall_id = "5f661095-3645-4e44-ac39-752e417c2174",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Corpses of the Lost",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::SKELETON),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 0)
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::SKELETON),
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(KeywordSet::HASTE)
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::SKELETON_PIRATE_2_2_BLACK
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMayPayLifeThen {
                player: PlayerRel::You,
                life: Amount::Fixed(1),
                effects: &[Effect::bounce(TargetSpec::ThisObject)]
            }],
            condition = Some(Condition::DescendedThisTurn)
        ),
    ],
);
