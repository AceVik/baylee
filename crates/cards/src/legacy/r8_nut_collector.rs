//! Nut Collector before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::NUT_COLLECTOR,
    oracle_id = "4e1bc03c-e131-4422-beba-0a45a26fdf43",
    scryfall_id = "32980fc5-32ef-4f6d-8972-7a9e122c02e2",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Nut Collector",
        mana_cost = mana!("{5}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::DRUID],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[Effect::CreateToken {
                    token: &generated_tokens::SQUIRREL_1_1_GREEN
                }]
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::SQUIRREL)
            ]),
            Modifier::ModifyPT(2, 2),
            condition = Some(Condition::GraveyardCountAtLeast(7))
        ),
    ],
);
