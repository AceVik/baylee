//! Ending the turn and the combat phase (CR 725), played by cards nobody
//! printed.
//!
//! - The stack goes to exile, the spell that says it included, and an
//!   ability on it is gone (725.1b, 725.2b).
//! - What had triggered before that never goes on the stack (725.1a); what
//!   triggers on the way does, in the cleanup step, where the players then
//!   get priority (725.1f).
//! - The turn goes to its cleanup step past every step between, so "at the
//!   beginning of the end step" does not happen (725.1d), and the player
//!   whose turn it is discards.
//! - Combat goes to the next phase with everybody out of combat and no end
//!   of combat step (725.2c–d), and outside a combat phase nothing happens
//!   (725.2g).
//! - The rest of the resolution still happens (*Glorious End*).
//! - An ability that triggers only once each turn has done so though it never
//!   went on the stack, and does not again in the cleanup step (603.2h).

use super::*;
use baylee_cards_dsl::{
    Amount, DelayedStep, DelayedTriggerWhen, Filter, PlayerRel, StepKind, Trigger, TriggerRemember,
    spell, triggered,
};
use baylee_core::ids::Defender;

const CLOCK: u32 = 7510;
const FINALE: u32 = 7511;
const SONG: u32 = 7512;
const MARTYR: u32 = 7513;
const HERALD: u32 = 7514;
const FILLER: u32 = 7515;
const MOLE: u32 = 7637;

/// What the Clock's abilities are.
const END_TURN: u32 = 0;
const END_COMBAT: u32 = 1;
const KILL_THEN_END: u32 = 2;
const BURN_THEN_END: u32 = 3;
const END_THEN_OWE: u32 = 4;
const DISCARD_THEN_END: u32 = 5;

static CLOCK_ABILITIES: &[AbilityDef] = &[
    free(&[Effect::EndTheTurn], None),
    free(&[Effect::EndCombatPhase, Effect::gain_life(1)], None),
    free(
        &[
            Effect::DestroyAll {
                filter: &Filter::CREATURE,
                no_regen: false,
            },
            Effect::EndTheTurn,
        ],
        None,
    ),
    free(
        &[
            Effect::DealDamageEach {
                amount: Amount::Fixed(2),
                filter: &Filter::CREATURE,
            },
            Effect::EndTheTurn,
        ],
        None,
    ),
    free(
        &[
            Effect::EndTheTurn,
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: Some(PlayerRel::You),
                    this_turn_only: false,
                    recurring: false,
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::None,
                effects: &[Effect::LoseLife {
                    amount: Amount::Fixed(3),
                    target: PlayerRel::You,
                }],
            },
        ],
        None,
    ),
    free(
        &[
            Effect::DiscardForPlayers {
                who: PlayerRel::You,
                count: 1,
            },
            Effect::EndTheTurn,
        ],
        None,
    ),
];
static FINALE_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::EndTheTurn])];
static SONG_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::gain_life(7)])];
static MARTYR_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&Filter::This),
    &[Effect::gain_life(5)]
)];
static MOLE_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::Discarded {
        who: PlayerRel::You,
        filter: &Filter::Any,
    },
    &[Effect::gain_life(5)],
    once_per_turn = true
)];
static HERALD_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::End,
        whose: PlayerRel::EachPlayer,
    },
    &[Effect::gain_life(1)]
)];

fn board(mine: &[u32], hand: &[u32], theirs: &[u32]) -> Bench {
    let instant = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    bench_now(
        7_510,
        vec![
            artifact(CLOCK, "Clock", CLOCK_ABILITIES),
            artifact(HERALD, "Herald", HERALD_ABILITIES),
            artifact(FILLER, "Filler", &[]),
            artifact(MOLE, "Mole", MOLE_ABILITIES),
            instant(FINALE, "Finale", FINALE_ABILITIES),
            instant(SONG, "Song", SONG_ABILITIES),
            card(
                MARTYR,
                creature_face("Martyr", "{0}", 2, 2),
                KeywordSet::EMPTY,
                MARTYR_ABILITIES,
            ),
        ],
        [
            Seat::with(mine).holding(hand).at(20),
            Seat::with(theirs).at(20),
        ],
    )
}

fn cast(engine: &mut Bench, index: u32) {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("the spell is cast");
}

/// Activates ability `index` of my Clock.
fn tick(engine: &mut Bench, index: u32) {
    let clock = the(engine, ZoneLocation::Battlefield, CLOCK);
    activate(engine, me(), clock, index);
}

/// Passes priority until the turn is `seat`'s.
fn to_turn_of(engine: &mut Bench, seat: PlayerId) {
    walk_until(engine, |e| {
        e.state().turn.active == seat && matches!(e.pending(), Pending::Priority { .. })
    });
}

#[test]
fn the_turn_ends_with_everything_on_the_stack_in_exile() {
    let mut engine = board(&[CLOCK, HERALD], &[SONG], &[]);
    to_main(&mut engine, me());
    cast(&mut engine, SONG);
    tick(&mut engine, END_TURN);
    to_turn_of(&mut engine, them());
    assert_eq!(objects(&engine, ZoneLocation::Exile(me()), SONG).len(), 1);
    assert!(engine.state().zones.stack_is_empty());
    assert_eq!(
        life(&engine, me()),
        20,
        "neither the exiled spell nor an end step that never began"
    );
}

#[test]
fn the_spell_that_ends_the_turn_is_exiled_too() {
    let mut engine = board(&[], &[FINALE], &[]);
    to_main(&mut engine, me());
    cast(&mut engine, FINALE);
    to_turn_of(&mut engine, them());
    assert_eq!(objects(&engine, ZoneLocation::Exile(me()), FINALE).len(), 1);
    assert!(objects(&engine, ZoneLocation::Graveyard(me()), FINALE).is_empty());
}

#[test]
fn the_player_whose_turn_it_is_discards() {
    let mut engine = board(&[CLOCK], &[FILLER; 9], &[]);
    to_main(&mut engine, me());
    let held = objects(&engine, ZoneLocation::Hand(me()), FILLER);
    let over = engine.state().zones.list(ZoneLocation::Hand(me())).len() - 7;
    tick(&mut engine, END_TURN);
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. })
    });
    assert_eq!(engine.state().turn.step, crate::turn::Step::Cleanup);
    assert_eq!(engine.state().turn.active, me());
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: held[..over].to_vec(),
            },
        )
        .expect("down to seven");
    to_turn_of(&mut engine, them());
}

#[test]
fn what_had_triggered_before_the_turn_ends_never_goes_on_the_stack() {
    let mut engine = board(&[CLOCK, MARTYR], &[], &[]);
    to_main(&mut engine, me());
    tick(&mut engine, KILL_THEN_END);
    to_turn_of(&mut engine, them());
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(me()), MARTYR).len(),
        1
    );
    assert_eq!(life(&engine, me()), 20);
}

#[test]
fn a_trigger_that_never_went_on_the_stack_was_the_one_of_this_turn() {
    for (ability, gained) in [(DISCARD_THEN_END, 0), (END_TURN, 5)] {
        let mut engine = board(&[CLOCK, MOLE], &[FILLER; 9], &[]);
        to_main(&mut engine, me());
        tick(&mut engine, ability);
        for _ in 0..40 {
            if engine.state().turn.active == them()
                && matches!(engine.pending(), Pending::Priority { .. })
            {
                break;
            }
            walk_until(&mut engine, |e| {
                !matches!(e.pending(), Pending::Priority { .. }) || e.state().turn.active == them()
            });
            let too_many = match engine.pending() {
                Pending::DiscardChoice { count, .. } => usize::from(*count),
                Pending::ChooseCards { min, .. } => usize::from(*min),
                _ => continue,
            };
            let hand = engine.state().zones.list(ZoneLocation::Hand(me()))[..too_many].to_vec();
            engine
                .apply(me(), PlayerAction::ChooseObjects { objects: hand })
                .expect("so many of my hand");
        }
        assert_eq!(engine.state().turn.active, them());
        assert_eq!(life(&engine, me()), 20 + gained, "ability {ability}");
    }
}

#[test]
fn what_triggers_as_the_turn_ends_goes_on_the_stack_in_the_cleanup_step() {
    let mut engine = board(&[CLOCK, MARTYR], &[], &[]);
    to_main(&mut engine, me());
    tick(&mut engine, BURN_THEN_END);
    walk_until(&mut engine, |e| {
        e.state().turn.step == crate::turn::Step::Cleanup
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Stack).len(),
        1,
        "the creature died once the stack was gone"
    );
    to_turn_of(&mut engine, them());
    assert_eq!(life(&engine, me()), 25);
}

#[test]
fn the_rest_of_the_resolution_still_happens() {
    let mut engine = board(&[CLOCK], &[], &[]);
    to_main(&mut engine, me());
    tick(&mut engine, END_THEN_OWE);
    to_turn_of(&mut engine, them());
    assert_eq!(life(&engine, me()), 20, "my end step was skipped");
    to_turn_of(&mut engine, me());
    to_turn_of(&mut engine, them());
    assert_eq!(life(&engine, me()), 17, "the debt waited for the next one");
}

/// Two attackers of theirs in their declare blockers step, my priority.
fn attacked() -> Bench {
    let mut engine = board(&[CLOCK], &[SONG], &[MARTYR, HERALD]);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == them()),
    );
    let martyr = the(&engine, ZoneLocation::Battlefield, MARTYR);
    engine
        .apply(
            them(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(martyr, Defender::Player(me()))],
            },
        )
        .expect("the attack is legal");
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    engine
}

#[test]
fn the_combat_phase_ends_before_any_damage() {
    let mut engine = attacked();
    let before = life(&engine, me());
    cast(&mut engine, SONG);
    tick(&mut engine, END_COMBAT);
    walk_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && matches!(e.pending(), Pending::Priority { .. })
    });
    assert_eq!(engine.state().turn.active, them(), "their turn goes on");
    assert!(engine.state().combat.attackers().is_empty());
    assert_eq!(objects(&engine, ZoneLocation::Exile(me()), SONG).len(), 1);
    assert_eq!(
        life(&engine, me()),
        before + 1,
        "no damage, no song, and the instruction after it carried out"
    );
}

#[test]
fn outside_combat_the_combat_phase_does_not_end() {
    let mut engine = board(&[CLOCK], &[SONG], &[]);
    to_main(&mut engine, me());
    cast(&mut engine, SONG);
    tick(&mut engine, END_COMBAT);
    settle(&mut engine, me());
    assert_eq!(engine.state().turn.phase, Phase::FirstMain);
    assert_eq!(life(&engine, me()), 28, "the spell resolves as ever");
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(me()), SONG).len(),
        1
    );
}
