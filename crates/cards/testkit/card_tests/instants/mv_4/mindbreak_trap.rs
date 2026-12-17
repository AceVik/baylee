//! `cards/instants/mv_4/mindbreak_trap.rs`, played.
//!
//! Oracle:
//! - "If an opponent cast three or more spells this turn, you may pay {0}
//!   rather than pay this spell's mana cost."
//! - "Exile any number of target spells."
//!
//! Rulings (2025-09-19): the condition counts spells cast, resolved or not;
//! one opponent must cast three (three opponents casting one each won't
//! work, played in the engine's `spells_cast_by_one_player` tests); an
//! exiled spell isn't countered, so a spell that can't be countered is
//! exiled all the same.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn mindbreak_trap() -> CardIndex {
    card_index("48712d36-5c13-4ded-87a4-68106da4a5cd")
}

fn on_stack(engine: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    engine.state().zones.list(ZoneLocation::Stack).clone()
}

/// In P0's exile: every spell exiled here is P0's.
fn in_exile(engine: &Engine<RegistryLookup>, card: CardIndex) -> bool {
    engine
        .state()
        .zones
        .list(ZoneLocation::Exile(P0))
        .iter()
        .any(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == card))
        })
}

/// P1 casts the Trap from hand and answers the cast questions: `free` picks
/// the alternative cost when it is offered; the targets are `targets`.
/// Returns the targets the engine offered.
fn trap(engine: &mut Engine<RegistryLookup>, free: bool, targets: &[ObjectId]) -> Vec<ObjectId> {
    let card = in_hand(engine, P1, mindbreak_trap()).expect("the Trap is in P1's hand");
    engine
        .apply(P1, PlayerAction::CastSpell { card })
        .expect("the Trap is cast");
    let mut offered = Vec::new();
    for _ in 0..6 {
        match engine.pending().clone() {
            Pending::ChooseCastMode { options, .. } => {
                let pick = options
                    .iter()
                    .position(|o| matches!(o.kind, CastModeKind::Alternative(0)) == free)
                    .expect("the wanted cost is offered");
                engine.apply(P1, PlayerAction::ChooseMode(pick)).unwrap();
            }
            Pending::ChooseTargets { options, .. } => {
                offered = options.clone();
                engine
                    .apply(
                        P1,
                        PlayerAction::ChooseTargets {
                            objects: targets.to_vec(),
                            players: vec![],
                        },
                    )
                    .expect("the targets came out of the offer");
            }
            _ => break,
        }
    }
    offered
}

/// Paid in full, it exiles every spell it targets — two of them here — and
/// never offers itself as a target (CR 115.5).
#[test]
fn mindbreak_trap_exiles_any_number_of_target_spells() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[index::LIGHTNING_BOLT, index::SHOCK],
        &[mindbreak_trap()],
    );
    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, P0, index::LIGHTNING_BOLT);
    lk::aim(&mut engine, &[], &[P1]);
    cast_with_floating(&mut engine, P0, index::SHOCK);
    lk::aim(&mut engine, &[], &[P1]);
    let spells = on_stack(&engine);
    assert_eq!(spells.len(), 2);

    lk::pass_once(&mut engine);
    let life = lk::life(&engine, P1);
    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::Colorless, 2), (ManaColor::Blue, 2)],
    );
    let offered = trap(&mut engine, false, &spells);
    let trap_object = *on_stack(&engine).last().expect("the Trap is on the stack");
    assert!(
        !offered.contains(&trap_object),
        "a spell can't target itself: {offered:?}"
    );
    lk::settle(&mut engine);

    assert!(in_exile(&engine, index::LIGHTNING_BOLT));
    assert!(in_exile(&engine, index::SHOCK));
    assert_eq!(lk::life(&engine, P1), life, "neither spell resolved");
}

/// "Any number" includes none: the Trap is cast with no target and does
/// nothing; the spell it could have named resolves.
#[test]
fn mindbreak_trap_may_target_no_spell() {
    let mut engine = lk::game(SEED, &[], &[], &[index::GRIZZLY_BEARS], &[mindbreak_trap()]);
    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P0, index::GRIZZLY_BEARS);
    lk::pass_once(&mut engine);
    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::Colorless, 2), (ManaColor::Blue, 2)],
    );
    trap(&mut engine, false, &[]);
    lk::settle(&mut engine);
    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, P1, mindbreak_trap()).is_some());
}

/// Exiling isn't countering: a spell that can't be countered leaves the
/// stack for exile and never resolves.
#[test]
fn mindbreak_trap_exiles_a_spell_that_cant_be_countered() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[index::THRUN_THE_LAST_TROLL],
        &[mindbreak_trap()],
    );
    lk::float(&mut engine, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, P0, index::THRUN_THE_LAST_TROLL);
    let thrun = on_stack(&engine);
    lk::pass_once(&mut engine);
    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::Colorless, 2), (ManaColor::Blue, 2)],
    );
    trap(&mut engine, false, &thrun);
    lk::settle(&mut engine);
    assert!(in_exile(&engine, index::THRUN_THE_LAST_TROLL));
    assert!(on_battlefield(&engine, P0, index::THRUN_THE_LAST_TROLL).is_none());
}

/// The opponent casts three Ornithopters, which resolve, and a Grizzly
/// Bears: from the third cast on, the Trap costs {0} for P1, who has no
/// mana at all. After two casts it can't be cast; the casts count whether
/// the spells resolved or not.
#[test]
fn mindbreak_trap_is_free_once_an_opponent_cast_three_spells() {
    for revision in [0, baylee_core::preset::RULES_REVISION] {
        let mut engine = lk::game_at_with(
            revision,
            SEED,
            &[],
            &[],
            &[
                index::ORNITHOPTER,
                index::ORNITHOPTER,
                index::ORNITHOPTER,
                index::GRIZZLY_BEARS,
            ],
            &[mindbreak_trap()],
            |e| {
                panic!(
                    "nothing was expected before the main phase, got {:?}",
                    e.pending()
                )
            },
        );
        for n in 1..=3 {
            let card = in_hand(&engine, P0, index::ORNITHOPTER).expect("an Ornithopter");
            engine.apply(P0, PlayerAction::CastSpell { card }).unwrap();
            // P1 is asked with the Ornithopter still on the stack: a cast
            // counts as it is made, resolved or not.
            lk::pass_once(&mut engine);
            assert_eq!(
                lk::castable(&engine, P1, mindbreak_trap()),
                n == 3,
                "after {n} casts, with no mana, the Trap is castable: {}",
                n == 3
            );
            lk::settle(&mut engine);
        }
        lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut engine, P0, index::GRIZZLY_BEARS);
        let bears = on_stack(&engine);
        lk::pass_once(&mut engine);
        assert_eq!(lk::pool_total(&engine, P1), 0, "P1 has no mana");
        assert!(
            lk::castable(&engine, P1, mindbreak_trap()),
            "three casts by one opponent: the Trap costs {{0}}"
        );
        trap(&mut engine, true, &bears);
        lk::settle(&mut engine);
        assert!(
            in_exile(&engine, index::GRIZZLY_BEARS),
            "revision {revision}"
        );
        assert_eq!(
            all_on_battlefield(&engine, P0, index::ORNITHOPTER).len(),
            3,
            "the three Ornithopters resolved"
        );
    }
}
