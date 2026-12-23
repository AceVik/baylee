//! Players an effect makes lose the game (`Effect::PlayersLoseGame`).

use super::*;
use crate::choice::PlayerAction;
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, Filter, PlayerRel, TargetReq, TargetSpec, Trigger, activated,
    triggered,
};
use baylee_core::ids::Defender;

const DOOR: u32 = 99_830;
const FIEND: u32 = 99_831;

const fn free(effects: &'static [Effect]) -> AbilityDef {
    activated!(baylee_cards_dsl::Cost::FREE, effects)
}

static DOORS: &[AbilityDef] = &[
    activated!(
        baylee_cards_dsl::Cost::FREE,
        &[Effect::PlayersLoseGame {
            who: PlayerRel::Chosen,
            provided: None,
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),
    free(&[Effect::PlayersLoseGame {
        who: PlayerRel::EachPlayer,
        provided: Some(&Condition::AmountCompare {
            left: &Amount::LifeTotal(PlayerRel::EventPlayer),
            op: AmountCmp::Equal,
            right: &Amount::Fixed(13),
        }),
    }]),
];
static FIENDS: &[AbilityDef] = &[triggered!(
    Trigger::DealsCombatDamageToPlayer(&Filter::This),
    &[Effect::PlayersLoseGame {
        who: PlayerRel::DamagedPlayer,
        provided: None,
    }]
)];

fn table<const N: usize>(seats: [Seat; N]) -> Bench {
    let mut engine = bench_now(
        99_830,
        vec![
            card(
                DOOR,
                face("Test door", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                DOORS,
            ),
            card(
                FIEND,
                creature_face("Test fiend", "{0}", 1, 1),
                KeywordSet::EMPTY,
                FIENDS,
            ),
        ],
        seats,
    );
    to_main(&mut engine, me());
    engine
}

fn with_life(engine: &mut Bench, life: [i32; 3]) {
    for (player, life) in [PlayerId::new(0), PlayerId::new(1), PlayerId::new(2)]
        .into_iter()
        .zip(life)
    {
        let gain = life - engine.state().players[player.get() as usize].life;
        engine.state.players[player.get() as usize].life += gain;
    }
}

#[test]
fn the_player_who_was_dealt_the_damage_loses_and_the_game_goes_on() {
    let mut engine = table([Seat::with(&[FIEND]), Seat::with(&[]), Seat::with(&[])]);
    let fiend = the(&engine, ZoneLocation::Battlefield, FIEND);
    let hit = PlayerId::new(2);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(fiend, Defender::Player(hit))],
            },
        )
        .expect("it can attack");
    walk_until(&mut engine, |e| {
        e.state().has_left(hit) || e.state().turn.active != me()
    });
    let left = [0, 1, 2].map(|p| engine.state().has_left(PlayerId::new(p)));
    assert_eq!(left, [false, false, true]);
    assert_eq!(engine.state().game_end, None);
}

#[test]
fn everybody_it_is_true_of_loses_at_once_the_controller_too() {
    let mut engine = table([Seat::with(&[DOOR]), Seat::with(&[]), Seat::with(&[])]);
    with_life(&mut engine, [13, 14, 13]);
    let door = the(&engine, ZoneLocation::Battlefield, DOOR);
    activate(&mut engine, me(), door, 1);
    walk_until(&mut engine, |e| matches!(e.pending(), Pending::GameOver(_)));
    let left = [0, 1, 2].map(|p| engine.state().has_left(PlayerId::new(p)));
    assert_eq!(left, [true, false, true]);
}

const COURT: u32 = 99_832;
static COURTS: &[AbilityDef] = &[
    // "At the beginning of each player's upkeep, you and that player each
    // gain 1 life."
    triggered!(
        Trigger::StepBegin {
            step: baylee_cards_dsl::StepKind::Upkeep,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::GainLifeFor {
            amount: Amount::Fixed(1),
            who: PlayerRel::YouAndActivePlayer,
        }]
    ),
    // "Whenever a creature deals combat damage to a player, you and that
    // player each gain 10 life."
    triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::CREATURE),
        &[Effect::GainLifeFor {
            amount: Amount::Fixed(10),
            who: PlayerRel::YouAndEventPlayer,
        }]
    ),
];

#[test]
fn you_and_that_player_are_two_players_or_one() {
    let mut engine = bench_now(
        99_832,
        vec![
            card(
                COURT,
                face("Test court", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                COURTS,
            ),
            card(
                FIEND,
                creature_face("Test fiend", "{0}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[COURT, FIEND]),
            Seat::with(&[]),
            Seat::with(&[]),
        ],
    );
    let lives = |engine: &Bench| [0, 1, 2].map(|p| life(engine, PlayerId::new(p)));
    to_main(&mut engine, me());
    assert_eq!(lives(&engine), [21, 20, 20], "I am one player, not two");
    let fiend = the(&engine, ZoneLocation::Battlefield, FIEND);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(fiend, Defender::Player(PlayerId::new(2)))],
            },
        )
        .expect("it can attack");
    to_main(&mut engine, them());
    assert_eq!(lives(&engine), [21 + 10 + 1, 20 + 1, 20 - 1 + 10]);
}
