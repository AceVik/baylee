//! `crates/cards/sets/2003/src/lgn/liege_of_the_axe.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn liege_of_the_axe() -> CardIndex {
    card_index("d838969a-b219-4964-bc7e-df0348392bbe")
}

/// Liege of the Axe ({3}{W} 2/3 Human Soldier, Vigilance, Morph {1}{W}):
/// attacking face down taps it (no vigilance while face down); turning it face
/// up for {1}{W} triggers "untap it", untapping it and restoring Vigilance.
#[test]
fn liege_of_the_axe_taps_face_down_and_untaps_when_turned_face_up() {
    let mut e = lk::game(SEED, &[], &[], &[liege_of_the_axe()], &[]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, liege_of_the_axe());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let liege = lk::obj(&e, lk::P0, liege_of_the_axe());
    assert!(!keywords(&e, liege).contains(KeywordSet::VIGILANCE));

    // Next turn, attack face down -> taps because face-down 2/2 lacks vigilance.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[liege]);
    lk::block(&mut e, &[]);
    assert!(lk::tapped(&e, liege), "face-down attacker tapped");

    // Flip face up for {1}{W} before combat damage: untaps via trigger and deals 2.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: liege,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(
        !lk::tapped(&e, liege),
        "turned-face-up trigger untapped Liege"
    );
    assert_eq!(pt(&e, liege), (2, 3));
    assert!(keywords(&e, liege).contains(KeywordSet::VIGILANCE));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);
}
