//! `cards/creatures/promo_w2a/snarling_undorak.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn snarling_undorak() -> CardIndex {
    card_index("a932e265-604a-4aed-b8a9-6234a3db16a5")
}

/// Snarling Undorak ({2}{G}{G} 3/3 Beast):
/// "{2}{G}: Target Beast creature gets +1/+1 until end of turn."
/// "Morph {1}{G}{G}"
#[test]
fn snarling_undorak_pumps_only_beast_creatures_until_end_of_turn() {
    let mut e = lk::game(
        SEED,
        &[snarling_undorak(), index::KALONIAN_TUSKER, grizzly_bears()],
        &[],
        &[],
        &[],
    );
    let undorak = lk::obj(&e, lk::P0, snarling_undorak());
    let tusker = lk::obj(&e, lk::P0, index::KALONIAN_TUSKER);
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    activate(&mut e, lk::P0, snarling_undorak(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Beast target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&undorak) && options.contains(&tusker));
    assert!(!options.contains(&bear), "Bear is not a Beast");
    lk::aim(&mut e, &[tusker], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, tusker), (4, 4), "Kalonian Tusker got +1/+1");
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, tusker), (3, 3), "pump wore off at end of turn");
}

#[test]
fn snarling_undorak_morph_casts_face_down_and_turns_face_up_for_1gg() {
    let mut e = lk::game(SEED, &[], &[], &[snarling_undorak()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, snarling_undorak());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let undorak = lk::obj(&e, lk::P0, snarling_undorak());
    assert!(
        e.state()
            .object(undorak)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, undorak), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: undorak,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {1}{G}{G} turns face up");
    assert_eq!(pt(&e, undorak), (3, 3));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}
