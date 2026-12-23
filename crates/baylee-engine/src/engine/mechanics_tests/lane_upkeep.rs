//! Cumulative upkeep whose price is something done (CR 702.24a).

use super::*;
use crate::choice::PlayerAction;
use baylee_cards_dsl::{
    Amount, Condition, Filter, PlayerRel, StepKind, TokenDef, Trigger, ZoneRef,
};
use baylee_cards_dsl::{counters, triggered};

const RIDERS: u32 = 99_835;
const PLAIN: u32 = 99_836;

static SURVIVOR: TokenDef = TokenDef {
    name: "Survivor",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};

/// "Cumulative upkeep—Have an opponent create a 1/1 Survivor."
static UPKEEP: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::Upkeep,
        whose: PlayerRel::You,
    },
    &[
        Effect::AddCounter {
            kind: counters::AGE,
            amount: Amount::Fixed(1),
        },
        Effect::ChooseOne {
            choices: &[
                Effect::Repeat {
                    times: Amount::CountersOnSource(counters::AGE),
                    effects: &[
                        Effect::ChoosePlayerFrom {
                            among: PlayerRel::EachOpponent,
                        },
                        Effect::CreateTokensFor {
                            player: PlayerRel::Chosen,
                            token: &SURVIVOR,
                            amount: Amount::Fixed(1),
                        },
                    ],
                },
                Effect::SacrificeSelf,
            ],
        },
    ],
    condition = Some(Condition::SourceMatches(&Filter::InZone(
        ZoneRef::Battlefield
    )))
)];

fn seat(player: u8) -> PlayerId {
    PlayerId::new(player)
}

fn table() -> (Bench, ObjectId) {
    let mut engine = bench_now(
        99_835,
        vec![
            card(
                RIDERS,
                creature_face("Test riders", "{0}", 3, 4),
                KeywordSet::EMPTY,
                UPKEEP,
            ),
            card(
                PLAIN,
                creature_face("Test plain", "{0}", 3, 4),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[RIDERS, PLAIN]),
            Seat::with(&[]),
            Seat::with(&[]),
        ],
    );
    let riders = the(&engine, ZoneLocation::Battlefield, RIDERS);
    walk_until(&mut engine, asks_to_pay);
    (engine, riders)
}

fn asks_to_pay(engine: &Bench) -> bool {
    matches!(engine.pending(), Pending::ChooseCastMode { player, .. } if *player == me())
}

fn age(engine: &Bench, riders: ObjectId) -> u16 {
    engine
        .state()
        .object(riders)
        .map_or(0, |it| it.counters.get(counters::AGE))
}

/// The creatures `player` controls.
fn creatures(engine: &Bench, player: PlayerId) -> usize {
    engine
        .state()
        .battlefield_seen()
        .filter_map(|id| engine.state().object(id))
        .filter(|it| {
            it.controller == player && it.characteristics().types.contains(TypeSet::CREATURE)
        })
        .count()
}

#[test]
fn the_price_is_asked_for_after_the_counter_and_paid_for_each() {
    let (mut engine, riders) = table();
    assert_eq!(age(&engine, riders), 1, "the counter is on it already");
    engine.apply(me(), PlayerAction::ChooseMode(0)).unwrap();
    engine
        .apply(me(), PlayerAction::ChoosePlayer(seat(2)))
        .unwrap();
    assert_eq!(
        (creatures(&engine, seat(1)), creatures(&engine, seat(2))),
        (0, 1)
    );

    // The next one costs two, and each may be another opponent's.
    walk_until(&mut engine, asks_to_pay);
    assert_eq!(age(&engine, riders), 2);
    engine.apply(me(), PlayerAction::ChooseMode(0)).unwrap();
    for player in [1, 2] {
        engine
            .apply(me(), PlayerAction::ChoosePlayer(seat(player)))
            .unwrap();
    }
    assert_eq!(
        (creatures(&engine, seat(1)), creatures(&engine, seat(2))),
        (1, 2)
    );
    assert_eq!(creatures(&engine, me()), 2, "paid, so it stays");
}

#[test]
fn who_does_not_pay_sacrifices_it() {
    let (mut engine, riders) = table();
    engine.apply(me(), PlayerAction::ChooseMode(1)).unwrap();
    settle(&mut engine, me());
    assert_ne!(
        engine.state().object(riders).map(|it| it.zone),
        Some(crate::zone::Zone::Battlefield)
    );
    assert_eq!(
        (creatures(&engine, seat(1)), creatures(&engine, seat(2))),
        (0, 0)
    );
}

#[test]
fn such_an_upkeep_is_cumulative_upkeep() {
    let (engine, riders) = table();
    let plain = the(&engine, ZoneLocation::Battlefield, PLAIN);
    let has = |id: ObjectId| {
        let object = engine.state().object(id).unwrap();
        crate::eval::matches(
            &Filter::HasCumulativeUpkeep,
            engine.state(),
            object,
            me(),
            id,
        )
    };
    assert_eq!((has(riders), has(plain)), (true, false));
}
