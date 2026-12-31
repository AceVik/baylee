//! Sorin, Imperious Bloodlord before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COND1: Filter = Filter::HasSubtype(subtypes::creature::VAMPIRE);

static SAC2: Filter = Filter::HasSubtype(subtypes::creature::VAMPIRE);

static PUT_FROM_HAND3: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
]);

card!(
    index = index::SORIN_IMPERIOUS_BLOODLORD,
    oracle_id = "fee680c6-afe2-4321-9d8a-8f81a612a53b",
    scryfall_id = "219d3e48-e0b1-472d-ac45-11c14b292c9e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sorin, Imperious Bloodlord",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::SORIN],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[
                Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::DEATHTOUCH.union(KeywordSet::LIFELINK),
                    duration: Duration::UntilEndOfTurn
                },
                Effect::IfCondition {
                    condition: Condition::ObjectMatches {
                        what: &TargetSpec::Object(&Filter::Any),
                        filter: &COND1
                    },
                    then: &[Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(1)
                    }],
                    otherwise: &[]
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
        loyalty!(
            1,
            &[
                Effect::MayDo {
                    effects: &[Effect::SacrificeFilter {
                        who: PlayerRel::You,
                        filter: &SAC2
                    }]
                },
                Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::Event(ReflexiveEvent::Sacrificed(&Filter::CREATURE)),
                    once: true,
                    condition: None,
                    targets: Some(TargetReq::one(TargetSpec::AnyTarget)),
                    remember: TriggerRemember::None,
                    effects: &[
                        Effect::DealDamage {
                            amount: Amount::Fixed(3),
                            target: TargetSpec::AnyTarget
                        },
                        Effect::gain_life(3)
                    ]
                }
            ]
        ),
        loyalty!(
            -3,
            &[Effect::PutFromHandOntoBattlefield {
                tapped: false,
                filter: &PUT_FROM_HAND3,
                mana_value: None,
                optional: true
            }]
        ),
    ],
);
