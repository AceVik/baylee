//! Sandbender Scavengers — {W}{B} — Creature — Human Rogue
//! Oracle: Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
//! Oracle: When this creature dies, you may exile it. When you do, return target creature card with mana value less than or equal to this creature's power from your graveyard to the battlefield.
//! Set: TLA #239 — Avatar: The Last Airbender | Scryfall ID: 9bfe0f7c-6dac-41d4-a013-109445158a5e | Oracle ID: 0feacc7c-b93e-4322-bc8b-b3c19006128e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Mana value less than or equal to this creature's power", read as it last
/// existed on the battlefield (CR 608.2h).
static WITHIN_ITS_POWER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CmcAtMostAmount(&Amount::EventPower),
]);

card!(
    index = index::SANDBENDER_SCAVENGERS,
    oracle_id = "0feacc7c-b93e-4322-bc8b-b3c19006128e",
    scryfall_id = "9bfe0f7c-6dac-41d4-a013-109445158a5e",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sandbender Scavengers",
        mana_cost = mana!("{W}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ROGUE],
        power = Some(1),
        toughness = Some(1)
    )],
    abilities = &[
        triggered!(
            Trigger::Sacrificed {
                who: PlayerRel::You,
                filter: &Filter::Another
            },
            &[Effect::AddCounterSource {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[
                Effect::MayDo {
                    effects: &[Effect::ExileSource]
                },
                Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::Event(ReflexiveEvent::ExiledThis),
                    once: true,
                    condition: None,
                    targets: Some(TargetReq::one(TargetSpec::CardInGraveyard(
                        &WITHIN_ITS_POWER,
                        PlayerRel::You
                    ))),
                    remember: TriggerRemember::None,
                    effects: &[Effect::GraveyardToBattlefield {
                        target: TargetSpec::CardInGraveyard(&WITHIN_ITS_POWER, PlayerRel::You),
                        owner_control: false,
                        counters: None
                    }]
                }
            ]
        )
    ],
);
