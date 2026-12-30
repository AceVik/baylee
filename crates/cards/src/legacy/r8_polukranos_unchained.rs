//! Polukranos, Unchained before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Condition = Condition::Escaped;

card!(
    index = index::POLUKRANOS_UNCHAINED,
    oracle_id = "649e7237-b38b-43e9-83f4-763751fb1bea",
    scryfall_id = "87858278-632c-4d82-b3a3-adfc6f2f4fc6",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Polukranos, Unchained",
        mana_cost = mana!("{2}{B}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::HYDRA],
        power = Some(0),
        toughness = Some(0),
        enter_modifiers = &[
            EnterModifier::WithCountersIf {
                kind: CounterKind::P1P1,
                count: Amount::Fixed(12),
                condition: Condition::Escaped
            },
            EnterModifier::WithCountersIf {
                kind: CounterKind::P1P1,
                count: Amount::Fixed(6),
                condition: Condition::Not(&CHECK1)
            }
        ],
        escape = Some(Escape {
            cost: mana!("{4}{B}{G}"),
            exile: 6
        }),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CountersPreventDamage(CounterKind::P1P1)
        ),
        activated!(
            cost!("{1}{B}{G}"),
            &[Effect::Fight {
                fighter: TargetSlot::This,
                foe: TargetSlot::First
            }],
            target = Some(TargetSpec::Object(&Filter::ANOTHER_CREATURE))
        ),
    ],
);
