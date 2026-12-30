//! Deep Forest Hermit before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DEEP_FOREST_HERMIT,
    oracle_id = "80e9a42e-f4f4-4bfc-91a2-ad124737dca2",
    scryfall_id = "3287775f-7bec-4e8f-bb8d-daf5ce92e4a8",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Deep Forest Hermit",
        mana_cost = mana!("{3}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::DRUID],
        power = Some(1),
        toughness = Some(1),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::Time,
            amount: Amount::Fixed(3)
        }],
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::RemoveCounterSelf {
                kind: CounterKind::Time,
                n: 1
            }],
            condition = Some(Condition::CountersOnSelf(CounterKind::Time, 1))
        ),
        triggered!(
            Trigger::LastCounterRemoved {
                kind: CounterKind::Time,
                by: None
            },
            &[Effect::SacrificeSelf]
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::SQUIRREL),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::CreateTokenN {
                token: &generated_tokens::SQUIRREL_1_1_GREEN,
                amount: Amount::Fixed(4)
            }]
        ),
    ],
);
