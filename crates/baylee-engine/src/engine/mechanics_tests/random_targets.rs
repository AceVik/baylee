//! `TargetChooser::AtRandom`: "target creature an opponent controls chosen at
//! random".

use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::{Filter, TargetSpec, Trigger};

const DRIVER: u32 = 99_790;
const BEAR: u32 = 99_791;
const RAIDER: u32 = 99_792;

const THEIR_CREATURE: TargetSpec = TargetSpec::Object(&Filter::OPPONENT_CREATURE);
const AT_RANDOM: Option<TargetReq> = Some(TargetReq::one(THEIR_CREATURE).chosen_at_random());
const DESTROY: &[Effect] = &[Effect::Destroy {
    target: THEIR_CREATURE,
    no_regen: false,
}];

static DRIVE: &[AbilityDef] = &[free(DESTROY, AT_RANDOM)];
static RAID: &[AbilityDef] = &[AbilityDef::Triggered {
    trigger: Trigger::ETB,
    effects: DESTROY,
    targets: AT_RANDOM,
    second_targets: None,
    third_targets: None,
    condition: None,
    zone: baylee_cards_dsl::TriggerZone::Battlefield,
    once_per_turn: false,
    resolves_if_targets_illegal: false,
}];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(BEAR, creature_face("Bear", "{2}", 2, 2), &[]),
        plain(RAIDER, creature_face("Raider", "{0}", 1, 1), RAID),
    ]
}

/// Which of the other seat's four Bears is gone after `act`, each being
/// there before; the first seat's own Bear must stay.
fn struck(seed: u64, act: impl Fn(&mut Bench)) -> usize {
    let mut engine = bench_now(
        seed,
        cards(),
        [
            Seat::with(&[DRIVER, BEAR]).holding(&[RAIDER]),
            Seat::with(&[BEAR; 4]),
        ],
    );
    to_main(&mut engine, me());
    let bears = |engine: &Bench, seat: PlayerId| -> Vec<ObjectId> {
        engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|id| {
                engine
                    .state()
                    .object(*id)
                    .is_some_and(|o| o.controller == seat && o.characteristics().power == Some(2))
            })
            .collect()
    };
    let before = bears(&engine, them());
    assert_eq!(before.len(), 4);
    act(&mut engine);
    settle(&mut engine, me());
    assert_eq!(bears(&engine, me()).len(), 1, "one's own is no target");
    let gone: Vec<usize> = before
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            engine
                .state()
                .object(**id)
                .is_none_or(|o| o.zone != Zone::Battlefield)
        })
        .map(|(index, _)| index)
        .collect();
    let [one] = gone[..] else {
        panic!("one target and no more: {gone:?}")
    };
    one
}

fn use_driver(engine: &mut Bench) {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, 0);
    // The ability is on the stack aimed at somebody, and nobody was asked.
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    let top = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("the ability");
    assert_eq!(engine.state().object(top).expect("it").targets.len(), 1);
}

fn cast_raider(engine: &mut Bench) {
    let raider = the(engine, ZoneLocation::Hand(me()), RAIDER);
    engine
        .apply(me(), PlayerAction::CastSpell { card: raider })
        .expect("the Raider is free");
    walk_until(engine, |e| {
        assert!(!matches!(e.pending(), Pending::ChooseTargets { .. }));
        e.state().zones.stack_is_empty()
    });
}

/// Nobody is asked, one legal target is hit, not always the same one, and
/// the same game hits the same one.
#[test]
fn an_activated_ability_aims_itself() {
    let hit: Vec<usize> = (790..806).map(|seed| struck(seed, use_driver)).collect();
    assert!(hit.iter().any(|one| *one != hit[0]), "{hit:?}");
    assert_eq!(struck(790, use_driver), hit[0]);
}

#[test]
fn a_triggered_ability_aims_itself() {
    let hit: Vec<usize> = (810..826).map(|seed| struck(seed, cast_raider)).collect();
    assert!(hit.iter().any(|one| *one != hit[0]), "{hit:?}");
}

/// With nothing to hit the ability cannot be activated, and the trigger is
/// not put on the stack (CR 603.3d).
#[test]
fn nothing_to_hit_is_no_target() {
    let mut engine = bench_now(
        830,
        cards(),
        [
            Seat::with(&[DRIVER, BEAR]).holding(&[RAIDER]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    let (_, legal) = offer(&engine);
    assert!(!legal.abilities.contains(&(driver, 0)));
    cast_raider(&mut engine);
    let raider = the(&engine, ZoneLocation::Battlefield, RAIDER);
    assert_eq!(
        engine.state().object(raider).expect("it").zone,
        Zone::Battlefield
    );
}
