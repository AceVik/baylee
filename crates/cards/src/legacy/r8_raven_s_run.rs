//! Raven's Run before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::Reference)]);

card!(
    index = index::RAVEN_S_RUN,
    oracle_id = "b53e06af-be18-4f75-9dd0-7494ec867b13",
    scryfall_id = "de770524-9afc-4971-842a-6ee0b81176fb",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Raven's Run",
        types = TypeSet::PLANE,
        castable_from_hand = false,
    ),],
    abilities = &[
        static_ability!(
            Filter::CREATURE,
            Modifier::AddKeyword(KeywordSet::WITHER),
            zone = ZoneRef::Command
        ),
        triggered!(
            Trigger::ChaosEnsues,
            &[
                Effect::AddCounter {
                    kind: CounterKind::M1M1,
                    amount: Amount::Fixed(1)
                },
                Effect::WithSecondTarget(&[Effect::AddCounter {
                    kind: CounterKind::M1M1,
                    amount: Amount::Fixed(2)
                }]),
                Effect::WithThirdTarget(&[Effect::AddCounter {
                    kind: CounterKind::M1M1,
                    amount: Amount::Fixed(3)
                }])
            ],
            zone = TriggerZone::Command,
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
            second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))),
            third_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
        ),
    ],
);
