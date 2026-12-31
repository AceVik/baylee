//! Harald Unites the Elves before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRAVE_CHOICE1: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::creature::ELF),
    Filter::HasSubtype(subtypes::planeswalker::TYVAR),
]);

static COUNTERS2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ELF),
    Filter::ControlledByYou,
]);

static TRIGGER3: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ELF),
    Filter::ControlledByYou,
]);

card!(
    index = index::HARALD_UNITES_THE_ELVES,
    oracle_id = "d0cc7e79-69dc-4f9d-9eed-1848f8ddb1be",
    scryfall_id = "e7c5f681-0145-45e9-b943-ca9784cfdea0",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Harald Unites the Elves",
        mana_cost = mana!("{2}{B}{G}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[
                Effect::Mill {
                    amount: Amount::Fixed(3),
                    target: PlayerRel::You
                },
                Effect::ChooseFromYourGraveyard {
                    filter: &GRAVE_CHOICE1,
                    destination: SearchDest::Battlefield,
                    tapped: false,
                    optional: true
                }
            ]
        ),
        chapter!(
            2,
            &[Effect::AddCounterFilter {
                filter: &COUNTERS2,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
        chapter!(
            3,
            &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::Attacks(&TRIGGER3),
                    watch: TriggerRemember::None,
                    duration: DelayedDuration::ThisTurn
                },
                condition: None,
                targets: Some(TargetReq::one(TargetSpec::Object(
                    &Filter::OPPONENT_CREATURE
                ))),
                remember: TriggerRemember::None,
                effects: &[Effect::PumpTarget {
                    power: Amount::NegXFixed(1),
                    toughness: Amount::NegXFixed(1),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }]
            }]
        ),
    ],
);
