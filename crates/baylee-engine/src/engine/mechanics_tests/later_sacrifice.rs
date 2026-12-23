//! "Create tokens. Sacrifice them at the beginning of the next end step": the
//! sacrifice is one ability on the stack, about all of them (CR 603.7).

use super::*;
use crate::turn::{Phase, Step};
use baylee_cards_dsl::prelude::encore;
use baylee_cards_dsl::{Amount, CopyCleanup, Filter, PlayerRel, TargetSpec, TokenDef};
use baylee_core::preset::RULES_REVISION;

const FORGE: u32 = 99_820;
const RAIDER: u32 = 99_821;

static SPARK: TokenDef = TokenDef {
    name: "Spark",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};
static FORGES: &[AbilityDef] = &[
    free(
        &[Effect::CreateTokenSized {
            token: &SPARK,
            amount: Amount::Fixed(1),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
            who: PlayerRel::You,
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::SacrificeAtNextEndStep,
        }],
        None,
    ),
    free(
        &[Effect::CounterTargetAbility],
        Some(TargetReq::one(TargetSpec::AbilityOnStack(&Filter::Any))),
    ),
];
static RAIDS_AGAIN: &[AbilityDef] = &[encore!("{1}")];
const MAKE: u32 = 0;
const COUNTER: u32 = 1;

/// The end step's own priority round, whatever waits on the stack.
fn in_my_end_step(engine: &Bench) -> bool {
    engine.state().turn.active == me()
        && engine.state().turn.step == Step::End
        && matches!(engine.pending(), Pending::Priority { player, .. } if *player == me())
}

/// The table in its end step after a Spark was made.
fn at_the_end_step(revision: u16) -> (Bench, ObjectId) {
    let forge = card(
        FORGE,
        face("Forge", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        FORGES,
    );
    let mut engine = bench_at(
        revision,
        820,
        vec![forge],
        [Seat::with(&[FORGE]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    let forge = the(&engine, ZoneLocation::Battlefield, FORGE);
    activate(&mut engine, me(), forge, MAKE);
    settle(&mut engine, me());
    let spark = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| *id != forge)
        .expect("a Spark");
    walk_until(&mut engine, in_my_end_step);
    (engine, spark)
}

fn stays(engine: &Bench, spark: ObjectId) -> bool {
    engine
        .state()
        .object(spark)
        .is_some_and(|o| o.zone == Zone::Battlefield)
}

fn stack(engine: &Bench) -> Vec<ObjectId> {
    engine.state().zones.list(ZoneLocation::Stack).clone()
}

#[test]
fn the_sacrifice_can_be_responded_to() {
    let (mut engine, spark) = at_the_end_step(RULES_REVISION);
    assert!(stays(&engine, spark), "it waits on the stack");
    assert_eq!(stack(&engine).len(), 1);
    settle(&mut engine, me());
    assert!(!stays(&engine, spark));

    // An older game has no ability to respond to.
    let (engine, spark) = at_the_end_step(5);
    assert!(!stays(&engine, spark) && stack(&engine).is_empty());
}

#[test]
fn a_countered_sacrifice_leaves_the_token() {
    let (mut engine, spark) = at_the_end_step(RULES_REVISION);
    let sacrifice = stack(&engine)[0];
    let forge = the(&engine, ZoneLocation::Battlefield, FORGE);
    activate(&mut engine, me(), forge, COUNTER);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![sacrifice],
                players: vec![],
            },
        )
        .expect("a target");
    walk_until(&mut engine, |e| holds_priority_in(e, them(), Step::Main));
    assert!(stays(&engine, spark));
}

/// Only its controller sacrifices it, and that player no longer has it.
#[test]
fn a_token_that_changed_hands_is_not_sacrificed() {
    let (mut engine, spark) = at_the_end_step(RULES_REVISION);
    let object = engine.state.object_mut(spark).expect("a Spark");
    object.set_controller(them());
    settle(&mut engine, me());
    assert!(stays(&engine, spark));
}

/// A creature card with encore, cast from the graveyard of the first of three
/// seats after combat: its two tokens, in that turn's end step.
fn encored(revision: u16) -> (Bench, Vec<ObjectId>) {
    let forge = card(
        FORGE,
        face("Forge", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        FORGES,
    );
    let raider = card(
        RAIDER,
        creature_face("Raider", "{1}", 2, 2),
        KeywordSet::EMPTY,
        RAIDS_AGAIN,
    );
    let mut engine = bench_at(
        revision,
        821,
        vec![forge, raider],
        [
            Seat::with(&[FORGE]).holding(&[RAIDER]),
            Seat::default(),
            Seat::default(),
        ],
    );
    walk_until(&mut engine, |e| {
        e.state().turn.active == me()
            && e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    let raider = the(&engine, ZoneLocation::Hand(me()), RAIDER);
    engine
        .state
        .move_object(
            raider,
            ZoneLocation::Graveyard(me()),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("it is put there");
    engine.state.players[0]
        .mana_pool
        .add(baylee_core::mana::ManaColor::Colorless, 1);
    engine.refresh_offer();
    activate(&mut engine, me(), raider, 0);
    settle(&mut engine, me());
    let forge = the(&engine, ZoneLocation::Battlefield, FORGE);
    let mut tokens = engine.state().zones.list(ZoneLocation::Battlefield).clone();
    tokens.retain(|id| *id != forge);
    assert_eq!(tokens.len(), 2, "one for each opponent");
    walk_until(&mut engine, in_my_end_step);
    (engine, tokens)
}

/// CR 702.141a: "Sacrifice them" is one ability for all tokens of an encore.
#[test]
fn one_ability_sacrifices_every_token_of_an_encore() {
    let (mut engine, tokens) = encored(RULES_REVISION);
    assert!(tokens.iter().all(|token| stays(&engine, *token)));
    assert_eq!(stack(&engine).len(), 1);
    settle(&mut engine, me());
    assert!(!tokens.iter().any(|token| stays(&engine, *token)));

    // An older game has no ability to respond to.
    let (engine, tokens) = encored(5);
    assert!(!tokens.iter().any(|token| stays(&engine, *token)));
    assert!(stack(&engine).is_empty());
}

/// One of them that is somebody else's by then stays, and the other goes.
#[test]
fn an_encore_token_that_changed_hands_is_not_sacrificed() {
    let (mut engine, tokens) = encored(RULES_REVISION);
    let object = engine.state.object_mut(tokens[0]).expect("a token");
    object.set_controller(them());
    settle(&mut engine, me());
    assert_eq!(
        [tokens[0], tokens[1]].map(|token| stays(&engine, token)),
        [true, false]
    );
}
