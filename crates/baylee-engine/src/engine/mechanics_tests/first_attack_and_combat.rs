//! "Attacks for the first time each turn", "the first combat phase of the
//! turn" and "the target of an activated ability" (15.12.2026):
//!
//! 1. `Condition::SourceAttackingForTheFirstTimeThisTurn` (CR 508.1, CR
//!    400.7) inside `Condition::TriggerOnly`: the declaration that triggers
//!    is the object's first this turn. A second combat's attack is not, the
//!    next turn's is.
//! 2. `Condition::FirstCombatPhaseOfTurn` (CR 506.1, CR 500.8): the first
//!    combat phase begun, even when it is an additional one created in the
//!    first main phase, and not the regular one after it. The count is in
//!    the state hash only in a game with a card that reads it, so a record
//!    without one keeps every hash it had.
//! 3. `TargetSourceKind::AbilityMatching` with `Filter::ActivatedAbilityFrom`
//!    (CR 602.1): an activated ability's target triggers, a spell's and a
//!    triggered ability's do not.
//! 4. The same watch limited to once each turn hears one activation aimed at
//!    two of your creatures once ("one or more … become the target", CR
//!    603.2c), and a second activation that turn not at all.
#![allow(clippy::too_many_lines)]

use super::*;
use crate::turn::Step;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{
    Condition, Filter, TargetReq, TargetSourceKind, TargetSpec, Trigger, triggered,
};
use baylee_core::ids::Defender;

const STRIKER: u32 = 99_960;
const EXTRA_COMBAT: u32 = 99_961;
const WATCHER: u32 = 99_962;
const PROD: u32 = 99_963;
const NUDGE: u32 = 99_964;
const BEAR: u32 = 99_965;
const CALLER: u32 = 99_966;

fn attack_with(engine: &mut Bench, attacker: ObjectId) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(attacker, Defender::Player(them()))],
            },
        )
        .expect("the attack is legal");
}

/// The next declare-attackers question of `me()`'s, past everything else.
fn next_attack_question(engine: &mut Bench) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
}

#[test]
fn a_first_attack_triggers_and_the_second_combat_s_attack_does_not() {
    // "Whenever this attacks for the first time each turn, you gain 1 life.
    // After this phase, there is an additional combat phase." Vigilance, so
    // it can attack in the second combat without an untap.
    static FIRST_ATTACK: &[AbilityDef] = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[
            Effect::gain_life(1),
            Effect::AdditionalCombatPhase {
                followed_by_main_phase: false,
            },
        ],
        condition = Some(Condition::TriggerOnly(
            &Condition::SourceAttackingForTheFirstTimeThisTurn
        )),
    )];
    let striker = card(
        STRIKER,
        creature_face("First Striker", "{2}", 2, 2),
        KeywordSet::VIGILANCE.union(KeywordSet::HASTE),
        FIRST_ATTACK,
    );
    let mut engine = bench(
        1501,
        vec![striker],
        [Seat::with(&[STRIKER]), Seat::default()],
    );
    let id = the(&engine, ZoneLocation::Battlefield, STRIKER);
    let start = life(&engine, me());

    attack_with(&mut engine, id);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), start + 1, "the first attack triggers");
    assert_eq!(triggered(&engine, id), 1);

    // The additional combat phase it made: the same object attacks again,
    // which is its second attack this turn.
    attack_with(&mut engine, id);
    settle(&mut engine, me());
    assert_eq!(
        triggered(&engine, id),
        1,
        "a second attack this turn does not"
    );
    assert_eq!(life(&engine, me()), start + 1);

    // My next turn: the first attack of that turn triggers again.
    walk_until(&mut engine, |e| e.state().turn.active == them());
    next_attack_question(&mut engine);
    attack_with(&mut engine, id);
    settle(&mut engine, me());
    assert_eq!(
        triggered(&engine, id),
        2,
        "the next turn's first attack does"
    );
}

#[test]
fn the_first_combat_phase_is_the_first_begun_even_an_additional_one() {
    // "Whenever this attacks, if it's the first combat phase of the turn,
    // you gain 1 life."
    static FIRST_COMBAT: &[AbilityDef] = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::gain_life(1)],
        condition = Some(Condition::FirstCombatPhaseOfTurn),
    )];
    // "{0}: After this main phase, there is an additional combat phase
    // followed by an additional main phase."
    static EXTRA: &[AbilityDef] = &[free(
        &[Effect::AdditionalCombatPhase {
            followed_by_main_phase: true,
        }],
        None,
    )];
    let striker = card(
        STRIKER,
        creature_face("First Combatant", "{2}", 2, 2),
        KeywordSet::VIGILANCE.union(KeywordSet::HASTE),
        FIRST_COMBAT,
    );
    let extra = card(
        EXTRA_COMBAT,
        face("Extra Combat", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        EXTRA,
    );
    let mut engine = bench(
        1502,
        vec![striker, extra],
        [Seat::with(&[STRIKER, EXTRA_COMBAT]), Seat::default()],
    );
    assert!(
        engine.state().per_turn.combat_phases.tracked,
        "a card that asks for the first combat phase turns the count on"
    );
    let id = the(&engine, ZoneLocation::Battlefield, STRIKER);
    let start = life(&engine, me());

    to_main(&mut engine, me());
    let artifact = the(&engine, ZoneLocation::Battlefield, EXTRA_COMBAT);
    activate(&mut engine, me(), artifact, 0);
    settle(&mut engine, me());

    // The additional combat comes first (CR 500.8) and is the turn's first.
    attack_with(&mut engine, id);
    settle(&mut engine, me());
    assert_eq!(engine.state().per_turn.combat_phases.begun, 1);
    assert_eq!(life(&engine, me()), start + 1, "the first combat phase");

    // The regular combat after the additional main phase is the second.
    attack_with(&mut engine, id);
    settle(&mut engine, me());
    assert_eq!(engine.state().per_turn.combat_phases.begun, 2);
    assert_eq!(
        life(&engine, me()),
        start + 1,
        "not the second combat phase"
    );
    assert_eq!(triggered(&engine, id), 1);
}

#[test]
fn a_game_without_a_reader_keeps_its_hash_whatever_the_combat_count() {
    let bear = card(
        BEAR,
        creature_face("Plain Bear", "{2}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let mut engine = bench(1503, vec![bear], [Seat::with(&[BEAR]), Seat::default()]);
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), Step::CombatBegin)
    });
    assert!(!engine.state().per_turn.combat_phases.tracked);
    assert_eq!(
        engine.state().per_turn.combat_phases.begun,
        1,
        "counted anyway"
    );
    let hash = engine.state().snapshot_hash();
    let mut changed = engine.state().clone();
    changed.per_turn.combat_phases.begun = 0;
    assert_eq!(
        changed.snapshot_hash(),
        hash,
        "untracked, the count is not hashed"
    );
    changed.per_turn.combat_phases.tracked = true;
    changed.per_turn.combat_phases.begun = 1;
    assert_ne!(changed.snapshot_hash(), hash, "tracked, it is");
}

#[test]
fn only_an_activated_ability_s_target_triggers_the_activated_ability_watch() {
    // "Whenever a creature you control becomes the target of an activated
    // ability, you gain 1 life."
    static WATCH: &[AbilityDef] = &[triggered!(
        Trigger::BecomesTargetEx {
            target: Some(&Filter::YOUR_CREATURE),
            you: false,
            any_player: false,
            source: TargetSourceKind::AbilityMatching(&Filter::ActivatedAbilityFrom(&Filter::Any)),
            source_controller: None,
            first_time_each_turn: false,
        },
        &[Effect::gain_life(1)],
    )];
    static TARGET_CREATURE: TargetReq = TargetReq::one(TargetSpec::Object(&Filter::CREATURE));
    // "{0}: Untap target creature."
    static PROD_ABILITY: &[AbilityDef] = &[free(&[Effect::UntapTarget], Some(TARGET_CREATURE))];
    // "Whenever this attacks, untap target creature."
    static CALLER_ABILITY: &[AbilityDef] = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::UntapTarget],
        targets = Some(TARGET_CREATURE),
    )];
    static NUDGE_SPELL: &[AbilityDef] = &[baylee_cards_dsl::spell!(
        &[Effect::UntapTarget],
        targets = Some(TARGET_CREATURE)
    )];
    let watcher = card(
        WATCHER,
        face("Activation Watcher", "{1}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        WATCH,
    );
    let prod = card(
        PROD,
        face("Prod", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        PROD_ABILITY,
    );
    let nudge = card(
        NUDGE,
        face("Nudge", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        NUDGE_SPELL,
    );
    let bear = card(
        BEAR,
        creature_face("Plain Bear", "{2}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let caller = card(
        CALLER,
        creature_face("Caller", "{2}", 1, 1),
        KeywordSet::HASTE,
        CALLER_ABILITY,
    );
    let mut engine = bench(
        1504,
        vec![watcher, prod, nudge, bear, caller],
        [
            Seat::with(&[WATCHER, PROD, BEAR, CALLER]).holding(&[NUDGE]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let start = life(&engine, me());
    let bear_id = the(&engine, ZoneLocation::Battlefield, BEAR);

    // A spell aimed at my creature: no.
    let nudge_id = the(&engine, ZoneLocation::Hand(me()), NUDGE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: nudge_id })
        .expect("a free instant casts");
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bear_id],
            },
        )
        .expect("the bear is a legal target");
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        start,
        "a spell's target does not trigger"
    );

    // An activated ability aimed at it: yes.
    let prod_id = the(&engine, ZoneLocation::Battlefield, PROD);
    activate(&mut engine, me(), prod_id, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bear_id],
            },
        )
        .expect("the bear is a legal target");
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        start + 1,
        "an activated ability's does"
    );

    // A triggered ability aimed at it: no.
    let caller_id = the(&engine, ZoneLocation::Battlefield, CALLER);
    attack_with(&mut engine, caller_id);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bear_id],
            },
        )
        .expect("the bear is a legal target");
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        start + 1,
        "a triggered ability's does not"
    );
}

#[test]
fn a_once_each_turn_watch_hears_two_targets_of_one_activation_once() {
    // "Whenever one or more creatures you control become the target of an
    // activated ability, you gain 1 life. This ability triggers only once
    // each turn."
    static WATCH: &[AbilityDef] = &[triggered!(
        Trigger::BecomesTargetEx {
            target: Some(&Filter::YOUR_CREATURE),
            you: false,
            any_player: false,
            source: TargetSourceKind::AbilityMatching(&Filter::ActivatedAbilityFrom(&Filter::Any)),
            source_controller: None,
            first_time_each_turn: false,
        },
        &[Effect::gain_life(1)],
        once_per_turn = true,
    )];
    static TWO_CREATURES: TargetReq = TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2);
    // "{0}: Untap two target creatures."
    static PROD_ABILITY: &[AbilityDef] = &[free(&[Effect::UntapTarget], Some(TWO_CREATURES))];
    let watcher = card(
        WATCHER,
        face("Wary Watcher", "{1}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        WATCH,
    );
    let prod = card(
        PROD,
        face("Double Prod", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        PROD_ABILITY,
    );
    let bear = card(
        BEAR,
        creature_face("Plain Bear", "{2}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let caller = card(
        CALLER,
        creature_face("Second Bear", "{2}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let mut engine = bench(
        1505,
        vec![watcher, prod, bear, caller],
        [Seat::with(&[WATCHER, PROD, BEAR, CALLER]), Seat::default()],
    );
    to_main(&mut engine, me());
    let start = life(&engine, me());
    let both = vec![
        the(&engine, ZoneLocation::Battlefield, BEAR),
        the(&engine, ZoneLocation::Battlefield, CALLER),
    ];
    let prod_id = the(&engine, ZoneLocation::Battlefield, PROD);
    for _ in 0..2 {
        activate(&mut engine, me(), prod_id, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: both.clone(),
                },
            )
            .expect("both bears are legal targets");
        settle(&mut engine, me());
    }
    assert_eq!(
        life(&engine, me()),
        start + 1,
        "one trigger for two targets, and none for the second activation"
    );
}
