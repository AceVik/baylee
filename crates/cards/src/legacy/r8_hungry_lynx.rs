//! Hungry Lynx before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::HasSubtype(subtypes::creature::RAT);

static COUNTERS2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::CAT),
    Filter::ControlledByYou,
]);

card!(
    index = index::HUNGRY_LYNX,
    oracle_id = "a5fdc358-25de-4a5b-b965-53a01df6019c",
    scryfall_id = "c0ad6f84-8ede-4411-9979-cefee255fa70",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Hungry Lynx",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::CAT),
                Filter::ControlledByYou
            ]),
            Modifier::ProtectionFrom(&Filter::HasSubtype(subtypes::creature::RAT))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::CreateTokensFor {
                player: PlayerRel::Chosen,
                token: &generated_tokens::RAT_1_1_BLACK_DEATHTOUCH,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
        triggered!(
            Trigger::Dies(&TRIGGER1),
            &[Effect::AddCounterFilter {
                filter: &COUNTERS2,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
