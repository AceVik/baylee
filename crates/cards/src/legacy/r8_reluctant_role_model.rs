//! Reluctant Role Model as rules revision 8 holds it: Survival required the
//! tapped creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

static TRIGGER2: Filter = Filter::Or(&[
    Filter::And(&[Filter::This, Filter::HasAnyCounter]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::Another,
        Filter::ControlledByYou,
        Filter::HasAnyCounter,
    ]),
]);

card!(
    index = index::RELUCTANT_ROLE_MODEL,
    oracle_id = "8d24c12a-a300-4199-b2a9-3d5ead8df617",
    scryfall_id = "4dde86d6-34a0-4b3b-a46a-d9941501d08c",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Reluctant Role Model",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SURVIVOR],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::SecondMain,
                whose: PlayerRel::You
            },
            &[Effect::PutCounterChoice {
                target: TargetSpec::ThisObject,
                choices: &[
                    CounterKind::Flying,
                    CounterKind::Lifelink,
                    CounterKind::P1P1
                ],
                amount: Amount::Fixed(1)
            }],
            condition = Some(Condition::SourceMatches(&CHECK1))
        ),
        triggered!(
            Trigger::Dies(&TRIGGER2),
            &[Effect::PutAllCountersFrom {
                donor: CounterDonor::Event,
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ],
);
