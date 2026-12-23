//! "Whenever a source you control deals damage, if at least one permanent or
//! player was dealt exactly 2 of that damage"
//! (`Trigger::DealsDamageOfExactly`, CR 603.2c, 510.2).
use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, TargetReq, TargetSpec, Trigger};
use baylee_cards_dsl::{spell, triggered};

const LISTENER: u32 = 8160;
/// 2 damage to each player and each creature.
const QUAKE: u32 = 8161;
/// 3 damage to each opponent and 2 damage to you.
const RECOIL: u32 = 8162;
/// 3 damage to any target.
const BOLT: u32 = 8163;
/// 2 damage to each opponent, 3 life, and 2 damage to each opponent again.
const ECHO: u32 = 8166;
const BEAR: u32 = 8164;
const GIANT: u32 = 8165;

const fn damage(amount: u32, target: TargetSpec) -> Effect {
    Effect::DealDamage {
        amount: Amount::Fixed(amount),
        target,
    }
}

static LISTENS: &[AbilityDef] = &[triggered!(
    Trigger::DealsDamageOfExactly {
        source: &Filter::ControlledByYou,
        amount: 2,
    },
    &[Effect::gain_life(10)]
)];
static QUAKES: &[AbilityDef] = &[spell!(&[
    damage(2, TargetSpec::Player(PlayerRel::EachPlayer)),
    Effect::damage_each(2, &Filter::CREATURE),
])];
static RECOILS: &[AbilityDef] = &[spell!(&[
    damage(3, TargetSpec::Player(PlayerRel::EachOpponent)),
    damage(2, TargetSpec::Player(PlayerRel::You)),
])];
static ECHOES: &[AbilityDef] = &[spell!(&[
    damage(2, TargetSpec::Player(PlayerRel::EachOpponent)),
    Effect::gain_life(3),
    damage(2, TargetSpec::Player(PlayerRel::EachOpponent)),
])];
static BOLTS: &[AbilityDef] = &[spell!(
    &[damage(3, TargetSpec::AnyTarget)],
    targets = Some(TargetReq::one(TargetSpec::AnyTarget))
)];

fn board(seed: u64, seats: [Seat; 2]) -> Bench {
    let instant = |index, abilities| {
        card(
            index,
            face("Test Instant", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let creature = |index, power, toughness| {
        card(
            index,
            creature_face("Test Creature", "{1}", power, toughness),
            KeywordSet::EMPTY,
            &[],
        )
    };
    let listener = face("Listener", "{2}", TypeSet::ENCHANTMENT);
    let mut e = bench_now(
        seed,
        vec![
            card(LISTENER, listener, KeywordSet::EMPTY, LISTENS),
            instant(QUAKE, QUAKES),
            instant(RECOIL, RECOILS),
            instant(BOLT, BOLTS),
            instant(ECHO, ECHOES),
            creature(BEAR, 2, 3),
            creature(GIANT, 3, 4),
        ],
        seats,
    );
    to_main(&mut e, me());
    e
}

fn cast(e: &mut Bench, seat: PlayerId, index: u32) {
    let card = the(e, ZoneLocation::Hand(seat), index);
    e.apply(seat, PlayerAction::CastSpell { card })
        .expect("a free instant");
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        e.apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .expect("the opponent");
    }
    settle(e, me());
}

fn heard(e: &Bench) -> usize {
    triggered(e, the(e, ZoneLocation::Battlefield, LISTENER))
}

#[test]
fn one_instruction_is_one_event_however_many_are_dealt_exactly_two() {
    let mut e = board(
        8160,
        [
            Seat::with(&[LISTENER, BEAR, GIANT]).holding(&[QUAKE, RECOIL, BOLT]),
            Seat::with(&[BEAR]),
        ],
    );
    cast(&mut e, me(), QUAKE);
    assert_eq!(heard(&e), 1, "two players and three creatures");
    cast(&mut e, me(), RECOIL);
    assert_eq!(heard(&e), 2, "three to one player, two to another");
    cast(&mut e, me(), BOLT);
    assert_eq!(heard(&e), 2, "three is not exactly two");
    assert_eq!(life(&e, me()), 20 - 2 - 2 + 2 * 10);
}

/// Two instructions of one spell are two events, whatever lies between them.
#[test]
fn two_instructions_that_deal_exactly_two_are_heard_twice() {
    let mut e = board(
        8163,
        [Seat::with(&[LISTENER]).holding(&[ECHO]), Seat::default()],
    );
    cast(&mut e, me(), ECHO);
    assert_eq!((heard(&e), life(&e, them())), (2, 20 - 4));
    assert_eq!(life(&e, me()), 20 + 3 + 2 * 10);
}

#[test]
fn a_source_an_opponent_controls_is_not_heard() {
    let mut e = board(
        8161,
        [Seat::with(&[LISTENER]), Seat::default().holding(&[QUAKE])],
    );
    walk_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    cast(&mut e, them(), QUAKE);
    assert_eq!((heard(&e), life(&e, me())), (0, 18));
}

/// Each attacker is a source of its own, and a step's damage is one event.
#[test]
fn combat_damage_is_heard_once_for_each_source_that_dealt_exactly_two() {
    let mut e = board(
        8162,
        [Seat::with(&[LISTENER, BEAR, BEAR, GIANT]), Seat::default()],
    );
    walk_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let Pending::ChooseAttackers { attackers, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(attackers.len(), 3);
    let defender = baylee_core::ids::Defender::Player(them());
    e.apply(
        me(),
        PlayerAction::DeclareAttackers {
            attackers: attackers.into_iter().map(|a| (a, defender)).collect(),
        },
    )
    .expect("all three attack");
    walk_until(&mut e, |e| {
        e.state().turn.phase == Phase::SecondMain && e.state().zones.stack_is_empty()
    });
    assert_eq!((heard(&e), life(&e, them())), (2, 20 - 7));
}
