//! What was destroyed this way, for each player who controlled it, and "if
//! another creature died this turn".

use super::*;
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, Filter, PlayerRel, TargetSpec, ThisWay, TokenDef, ZoneRef,
    activated,
};

const SWEEP: u32 = 99_880;
const BEAR: u32 = 99_881;
const ROCK: u32 = 99_882;

const NEW_TOKENS: u32 = 0;
const LIFE_LOST: u32 = 1;
const ONE_MORE: u32 = 2;

static CUB: TokenDef = TokenDef {
    name: "Cub",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};

const ALL: Effect = Effect::DestroyAll {
    filter: &Filter::CREATURE,
    no_regen: false,
};
const DEAD: ThisWay = ThisWay::Destroyed(&Filter::Any);

static SWEEPS: &[AbilityDef] = &[
    // "Destroy all creatures. For each creature destroyed this way, its
    // controller creates a 1/1 token."
    activated!(
        Cost::FREE,
        &[
            ALL,
            Effect::ForEachPlayer {
                players: PlayerRel::EachPlayer,
                effects: &[Effect::CreateTokensFor {
                    player: PlayerRel::EventPlayer,
                    token: &CUB,
                    amount: Amount::ThisWayBy {
                        what: DEAD,
                        who: PlayerRel::EventPlayer,
                    },
                }],
            },
        ]
    ),
    // "Destroy all creatures. Each player loses life equal to the number of
    // creatures they controlled that were destroyed this way."
    activated!(
        Cost::FREE,
        &[
            ALL,
            Effect::LoseLife {
                amount: Amount::ThisWayBy {
                    what: DEAD,
                    who: PlayerRel::Recipient,
                },
                target: PlayerRel::EachPlayer,
            },
        ]
    ),
    // "Destroy target creature. If another creature died this turn, you gain
    // 5 life."
    activated!(
        Cost::FREE,
        &[
            Effect::Destroy {
                target: TargetSpec::Object(&Filter::CREATURE),
                no_regen: false,
            },
            Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::EnteredThisTurn {
                        filter: &Filter::CREATURE,
                        from: Some(ZoneRef::Battlefield),
                        to: ZoneRef::Graveyard,
                        owner_or_ctrl: PlayerRel::EachPlayer,
                        exclude_source: false,
                    },
                    op: AmountCmp::AtLeast,
                    right: &Amount::Plus {
                        base: &Amount::ThisWay(ThisWay::Died(&Filter::CREATURE)),
                        offset: 1,
                    },
                },
                then: &[Effect::GainLife {
                    amount: Amount::Fixed(5),
                }],
                otherwise: &[],
            },
        ],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
];

fn board(seed: u64, mine: &[u32], others: &[u32]) -> (Bench, ObjectId) {
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(SWEEP, face("Sweep", "{0}", TypeSet::ARTIFACT), none, SWEEPS),
        card(BEAR, creature_face("Bear", "{1}{G}", 2, 2), none, &[]),
        card(
            ROCK,
            creature_face("Rock", "{4}", 0, 4),
            KeywordSet::INDESTRUCTIBLE,
            &[],
        ),
    ];
    let mut engine = bench(seed, cards, [Seat::with(mine), Seat::with(others)]);
    to_main(&mut engine, me());
    let sweep = the(&engine, ZoneLocation::Battlefield, SWEEP);
    (engine, sweep)
}

fn run(engine: &mut Bench, sweep: ObjectId, ability: u32) {
    activate(engine, me(), sweep, ability);
    settle(engine, me());
}

/// How many tokens I and my opponent control.
fn tokens(engine: &Bench) -> [usize; 2] {
    let state = engine.state();
    let of = |player| {
        let all = state.zones.list(ZoneLocation::Battlefield);
        all.iter()
            .filter_map(|&id| state.object(id))
            .filter(|o| o.card.is_none() && o.controller == player)
            .count()
    };
    [of(me()), of(them())]
}

/// What survives is not counted; a token that was destroyed is.
#[test]
fn a_token_for_each_creature_that_was_destroyed() {
    let (mut engine, sweep) = board(870, &[SWEEP, BEAR, ROCK], &[BEAR, BEAR]);
    run(&mut engine, sweep, NEW_TOKENS);
    assert_eq!(tokens(&engine), [1, 2]);
    run(&mut engine, sweep, NEW_TOKENS);
    assert_eq!(tokens(&engine), [1, 2], "each for one that was a token");
}

#[test]
fn life_for_each_creature_that_was_destroyed() {
    let (mut engine, sweep) = board(871, &[SWEEP, BEAR, ROCK], &[BEAR, BEAR]);
    run(&mut engine, sweep, LIFE_LOST);
    assert_eq!((life(&engine, me()), life(&engine, them())), (19, 18));
    run(&mut engine, sweep, LIFE_LOST);
    assert_eq!((life(&engine, me()), life(&engine, them())), (19, 18));
}

/// The creature this kills is not another one; an earlier one is, also when
/// this one survives.
#[test]
fn another_creature_died_this_turn() {
    let (mut engine, sweep) = board(872, &[SWEEP, ROCK], &[BEAR, BEAR]);
    let mut kill = |victim: u32| {
        let victim = objects(&engine, ZoneLocation::Battlefield, victim)[0];
        activate(&mut engine, me(), sweep, ONE_MORE);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![victim],
                    players: vec![],
                },
            )
            .expect("a legal target");
        settle(&mut engine, me());
        life(&engine, me())
    };
    assert_eq!(kill(ROCK), 20, "nothing died");
    assert_eq!(kill(BEAR), 20, "only this one died");
    assert_eq!(kill(BEAR), 25);
    assert_eq!(kill(ROCK), 30, "it need not die itself");
}
