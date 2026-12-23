//! `Filter::DealtDamageToPlayerThisTurn` and `Filter::HasToxic` against
//! made-up cards.

use super::*;
use crate::event::Cause;
use baylee_cards_dsl::{Amount, Filter, Modifier, PlayerRel, TargetSpec, TokenDef, static_ability};

const PINGER: u32 = 99_720;
const BEAR: u32 = 99_721;
const DRIVER: u32 = 99_722;
const TOXIC: u32 = 99_723;
const HUMBLE: u32 = 99_724;

const fn ping(target: PlayerRel) -> Effect {
    Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::Player(target),
    }
}
/// The Pinger's abilities, by index.
const HIT_ME: u32 = 0;
const HIT_RIVALS: u32 = 1;
const HIT_ONE: u32 = 2;
static PINGS: &[AbilityDef] = &[
    free(&[ping(PlayerRel::You)], None),
    free(&[ping(PlayerRel::EachOpponent)], None),
    free(
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: TargetSpec::AnyPlayer,
        }],
        Some(TargetReq::one(TargetSpec::AnyPlayer)),
    ),
];

static HIT_YOU: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::DealtDamageToPlayerThisTurn(PlayerRel::You),
]);
static HIT_OPPONENT: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::DealtDamageToPlayerThisTurn(PlayerRel::EachOpponent),
]);
static TOXIC_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::HasToxic]);
static MITE: TokenDef = TokenDef {
    name: "Mite",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    abilities: &[AbilityDef::Toxic { poison: 1 }],
    ..TokenDef::DEFAULT
};
/// The Driver's abilities, by index.
const DESTROY_WHO_HIT_YOU: u32 = 0;
const DESTROY_WHO_HIT_OPPONENTS: u32 = 1;
const DESTROY_TOXIC: u32 = 2;
const MAKE_MITE: u32 = 3;
static DRIVE: &[AbilityDef] = &[
    free(&[Effect::destroy_all(&HIT_YOU)], None),
    free(&[Effect::destroy_all(&HIT_OPPONENT)], None),
    free(&[Effect::destroy_all(&TOXIC_CREATURE)], None),
    free(&[Effect::CreateToken { token: &MITE }], None),
];
static HUMBLING: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::LoseAllAbilities
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(PINGER, creature_face("Pinger", "{0}", 2, 2), PINGS),
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(
            TOXIC,
            creature_face("Toxic", "{0}", 2, 2),
            &[AbilityDef::Toxic { poison: 2 }],
        ),
        plain(
            HUMBLE,
            face("Humble", "{0}", TypeSet::ENCHANTMENT),
            HUMBLING,
        ),
    ]
}

fn stands(engine: &Bench, index: u32) -> usize {
    objects(engine, ZoneLocation::Battlefield, index).len()
}

/// One of seat one's permanents does this, and the stack empties.
fn act(engine: &mut Bench, index: u32, ability: u32) {
    let source = the(engine, ZoneLocation::Battlefield, index);
    activate(engine, me(), source, ability);
    settle(engine, me());
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, cards(), seats);
    to_main(&mut engine, me());
    engine
}

/// Only the creature that dealt the damage, and only to the player asked.
#[test]
fn the_creature_that_dealt_damage_to_that_player_matches() {
    let mut engine = board(720, [Seat::with(&[PINGER, BEAR, DRIVER]), Seat::default()]);
    act(&mut engine, PINGER, HIT_RIVALS);
    act(&mut engine, DRIVER, DESTROY_WHO_HIT_YOU);
    assert_eq!(stands(&engine, PINGER), 1, "it hit the opponent, not you");
    act(&mut engine, PINGER, HIT_ME);
    act(&mut engine, DRIVER, DESTROY_WHO_HIT_YOU);
    assert_eq!((stands(&engine, PINGER), stands(&engine, BEAR)), (0, 1));
}

/// CR 400.7: a creature that left and came back is a new object and dealt
/// nothing.
#[test]
fn a_creature_that_came_back_has_dealt_nothing() {
    let mut engine = board(721, [Seat::with(&[PINGER, DRIVER]), Seat::default()]);
    act(&mut engine, PINGER, HIT_RIVALS);
    let pinger = the(&engine, ZoneLocation::Battlefield, PINGER);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for zone in [ZoneLocation::Exile(me()), ZoneLocation::Battlefield] {
        state
            .move_object(pinger, zone, ZonePosition::Top, Cause::DevCommand)
            .expect("the blink");
    }
    act(&mut engine, DRIVER, DESTROY_WHO_HIT_OPPONENTS);
    assert_eq!(stands(&engine, PINGER), 1);
}

/// "This turn": the next turn has forgotten it.
#[test]
fn the_next_turn_has_forgotten_it() {
    let mut engine = board(722, [Seat::with(&[PINGER, DRIVER]), Seat::default()]);
    act(&mut engine, PINGER, HIT_RIVALS);
    to_main(&mut engine, them());
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    act(&mut engine, DRIVER, DESTROY_WHO_HIT_OPPONENTS);
    assert_eq!(stands(&engine, PINGER), 1);
}

/// CR 800.4a: an opponent the damage took out of the game was dealt it, and
/// the seat that is left was dealt none.
#[test]
fn an_opponent_who_left_was_dealt_the_damage() {
    let mut engine = board(
        723,
        [
            Seat::with(&[PINGER, BEAR, DRIVER]),
            Seat::default().at(1),
            Seat::default(),
        ],
    );
    let pinger = the(&engine, ZoneLocation::Battlefield, PINGER);
    activate(&mut engine, me(), pinger, HIT_ONE);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .expect("the second seat is the target");
    settle(&mut engine, me());
    assert!(engine.state().has_left(them()), "the second seat is out");
    act(&mut engine, DRIVER, DESTROY_WHO_HIT_OPPONENTS);
    assert_eq!((stands(&engine, PINGER), stands(&engine, BEAR)), (0, 1));
}

/// CR 702.164a: toxic of any number, on a card and on a token, and none on a
/// creature that lost its abilities.
#[test]
fn toxic_is_read_off_the_abilities_it_has() {
    let mut engine = board(
        724,
        [Seat::with(&[TOXIC, BEAR, DRIVER]), Seat::with(&[TOXIC])],
    );
    act(&mut engine, DRIVER, MAKE_MITE);
    let tokens = |e: &Bench| {
        e.state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter(|id| e.state().object(**id).is_some_and(|o| !o.is_card()))
            .count()
    };
    assert_eq!(tokens(&engine), 1);
    act(&mut engine, DRIVER, DESTROY_TOXIC);
    assert_eq!(
        (
            stands(&engine, TOXIC),
            stands(&engine, BEAR),
            tokens(&engine)
        ),
        (0, 1, 0)
    );

    let mut engine = board(725, [Seat::with(&[TOXIC, HUMBLE, DRIVER]), Seat::default()]);
    act(&mut engine, DRIVER, DESTROY_TOXIC);
    assert_eq!(stands(&engine, TOXIC), 1, "it has no abilities");
}
