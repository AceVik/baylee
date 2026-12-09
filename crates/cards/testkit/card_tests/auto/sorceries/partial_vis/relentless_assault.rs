use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, LEYLINE_OF_ANTICIPATION};
use baylee_engine::turn::Step;

#[test]
fn relentless_assault_in_the_first_main_inserts_combat_and_main_before_regular_combat() {
    let assault = card_index("dc1c0e8c-d0c1-445c-968f-7dec91e5d5fc");
    let mut engine = lk::game_now(
        SEED,
        &[
            mountain(),
            mountain(),
            mountain(),
            mountain(),
            GRIZZLY_BEARS,
        ],
        &[],
        &[assault],
        &[],
    );
    let turn = engine.state().turn.number;
    cast_from_hand(&mut engine, lk::P0, assault);
    lk::settle(&mut engine);
    for phase in [
        Phase::Combat,
        Phase::SecondMain,
        Phase::Combat,
        Phase::SecondMain,
        Phase::Ending,
    ] {
        let previous = engine.state().turn.phase;
        pass_until(&mut engine, |e| e.state().turn.phase != previous);
        assert_eq!(engine.state().turn.phase, phase);
        assert_eq!(engine.state().turn.number, turn);
    }
}

#[test]
fn relentless_assault_cast_during_combat_untaps_attackers_without_scheduling_a_phase() {
    let assault = card_index("dc1c0e8c-d0c1-445c-968f-7dec91e5d5fc");
    let mut engine = lk::game_now(
        SEED,
        &[
            mountain(),
            mountain(),
            mountain(),
            mountain(),
            GRIZZLY_BEARS,
            LEYLINE_OF_ANTICIPATION,
        ],
        &[],
        &[assault],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, GRIZZLY_BEARS);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            lk::P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(lk::P1))],
            },
        )
        .unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::Priority { player, .. } if *player == lk::P0
    ));
    assert_eq!(engine.state().turn.step, Step::DeclareAttackers);
    assert!(is_tapped(&engine, bears));
    cast_from_hand(&mut engine, lk::P0, assault);
    lk::settle(&mut engine);
    assert!(!is_tapped(&engine, bears));
    assert!(engine.state().combat.is_attacking(bears));
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(lk::life(&engine, lk::P1), 18);
    pass_until(&mut engine, |e| e.state().turn.phase != Phase::SecondMain);
    assert_eq!(engine.state().turn.phase, Phase::Ending);
}
