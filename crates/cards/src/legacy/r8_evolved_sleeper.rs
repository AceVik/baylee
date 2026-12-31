//! Evolved Sleeper before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::HasSubtype(subtypes::creature::CLERIC),
]);

static CHECK2: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::HasSubtype(subtypes::creature::PHYREXIAN),
]);

card!(
    index = index::EVOLVED_SLEEPER,
    oracle_id = "12367806-5924-485c-814a-5b67dd79235e",
    scryfall_id = "ebeafbc2-0399-4335-8f63-76a3e085e8c6",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Evolved Sleeper",
        mana_cost = mana!("{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        activated!(
            cost!("{B}"),
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::HUMAN),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::CLERIC),
                    Duration::Indefinitely
                ),
                Effect::continuous(&Filter::This, Modifier::SetPT(2, 2), Duration::Indefinitely)
            ]
        ),
        activated!(
            cost!("{1}{B}"),
            &[
                Effect::IfCondition {
                    condition: Condition::SourceMatches(&CHECK1),
                    then: &[Effect::AddCounter {
                        kind: CounterKind::Deathtouch,
                        amount: Amount::Fixed(1)
                    }],
                    otherwise: &[]
                },
                Effect::IfCondition {
                    condition: Condition::SourceMatches(&CHECK1),
                    then: &[
                        Effect::continuous(
                            &Filter::This,
                            Modifier::AddSubtype(subtypes::creature::PHYREXIAN),
                            Duration::Indefinitely
                        ),
                        Effect::continuous(
                            &Filter::This,
                            Modifier::AddSubtype(subtypes::creature::HUMAN),
                            Duration::Indefinitely
                        ),
                        Effect::continuous(
                            &Filter::This,
                            Modifier::AddSubtype(subtypes::creature::CLERIC),
                            Duration::Indefinitely
                        ),
                        Effect::continuous(
                            &Filter::This,
                            Modifier::SetPT(3, 3),
                            Duration::Indefinitely
                        )
                    ],
                    otherwise: &[]
                }
            ]
        ),
        activated!(
            cost!("{1}{B}{B}"),
            &[
                Effect::IfCondition {
                    condition: Condition::SourceMatches(&CHECK2),
                    then: &[Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(1)
                    }],
                    otherwise: &[]
                },
                Effect::IfCondition {
                    condition: Condition::SourceMatches(&CHECK2),
                    then: &[Effect::draw(1)],
                    otherwise: &[]
                },
                Effect::IfCondition {
                    condition: Condition::SourceMatches(&CHECK2),
                    then: &[Effect::LoseLife {
                        amount: Amount::Fixed(1),
                        target: PlayerRel::You
                    }],
                    otherwise: &[]
                }
            ]
        ),
    ],
);
