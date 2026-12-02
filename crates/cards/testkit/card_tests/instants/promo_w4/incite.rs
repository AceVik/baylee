//! `cards/instants/mv_1/incite.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "304da0e0-9852-4ba5-a896-3c6bd703a64c"
fn incite() -> CardIndex {
    card_index("304da0e0-9852-4ba5-a896-3c6bd703a64c")
}

/// Incite (`{R}`): turns target creature red until end of turn and forces it
/// to attack this turn if able, reverting its color next turn.
#[test]
fn incite_turns_target_red_and_forces_it_to_attack_this_turn() {
    let mut engine = lk::game(SEED, &[], &[index::GRIZZLY_BEARS], &[incite()], &[]);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    reach_their_main_phase(&mut engine, P1);
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, incite(), &[bears], &[]);

    assert_eq!(
        engine
            .state()
            .object(bears)
            .expect("bears")
            .characteristics()
            .colors,
        ColorSet::from_slice(&[Color::Red]),
        "Grizzly Bears became red"
    );

    // At P1's Declare Attackers, declaring no attackers is illegal.
    let offered = lk::attackers_offered(&mut engine);
    assert!(offered.contains(&bears));
    assert!(
        engine
            .apply(P1, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "incited creature must attack if able"
    );
    let _ = lk::declare(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);

    // Color change wears off next turn.
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(
        engine
            .state()
            .object(bears)
            .expect("bears")
            .characteristics()
            .colors,
        ColorSet::from_slice(&[Color::Green])
    );
}
