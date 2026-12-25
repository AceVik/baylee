//! A commander in exile that a delayed ability returns (CR 603.7): its owner
//! is asked about the command zone all the same (CR 903.9a), and the state
//! says that it would come back, so that whoever answers can know.

use super::*;
use crate::zone::Zone;
use baylee_core::generated::index::{EERIE_INTERLUDE, FLICKERWISP, GHOSTWAY, SWORDS_TO_PLOWSHARES};

const ME: PlayerId = PlayerId::new(0);

/// Katara on the battlefield, and `exiler` cast on them: the question stands.
fn asked_after(exiler: CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let mut engine = Duel::new(12, forest())
        .commander(0, &[katara()])
        .battlefield(
            0,
            &[forest(), plains(), island(), plains(), plains(), plains()],
        )
        .hand(0, &[exiler])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, ME);
    let card = commander_of(&engine, ME);
    for land in [forest(), plains(), island()] {
        tap_land(&mut engine, ME, land);
    }
    engine.apply(ME, PlayerAction::CastSpell { card }).unwrap();
    pass_until(&mut engine, |e| resolved_and_back_to(e, ME, katara()));
    assert!(!engine.state().comes_back_from_exile(card), "in play");

    for _ in 0..3 {
        tap_land(&mut engine, ME, plains());
    }
    let spell = in_hand(&engine, ME, exiler);
    engine
        .apply(ME, PlayerAction::CastSpell { card: spell })
        .unwrap();
    let choosing =
        |e: &Engine<RegistryLookup>| matches!(e.pending(), Pending::ChooseTargets { .. });
    pass_until(&mut engine, |e| choosing(e) || asking_about_a_commander(e));
    if choosing(&engine) {
        engine
            .apply(
                ME,
                PlayerAction::ChooseObjects {
                    objects: vec![card],
                },
            )
            .unwrap();
        pass_until(&mut engine, asking_about_a_commander);
    }
    assert_eq!(zone_of(&engine, card), Zone::Exile);
    (engine, card)
}

#[test]
fn a_commander_left_in_exile_comes_back_where_the_state_says_so() {
    for (exiler, returns) in [
        (FLICKERWISP, true),
        (EERIE_INTERLUDE, true),
        (GHOSTWAY, true),
        (SWORDS_TO_PLOWSHARES, false),
    ] {
        for home in [false, true] {
            let (mut engine, card) = asked_after(exiler);
            assert_eq!(
                engine.state().comes_back_from_exile(card),
                returns,
                "{exiler:?}"
            );
            assert_eq!(answer_commander_zone(&mut engine, home), ME);
            assert_eq!(
                engine.state().comes_back_from_exile(card),
                returns && !home,
                "{exiler:?}"
            );
            pass_until(&mut engine, |e| own_main_phase(e, PlayerId::new(1)));
            let expected = match (home, returns) {
                (true, _) => Zone::Command,
                (false, true) => Zone::Battlefield,
                (false, false) => Zone::Exile,
            };
            assert_eq!(zone_of(&engine, card), expected, "{exiler:?}, {home}");
            assert!(!engine.state().comes_back_from_exile(card), "{exiler:?}");
        }
    }
}
