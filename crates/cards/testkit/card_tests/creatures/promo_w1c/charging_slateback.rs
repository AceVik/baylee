//! `cards/creatures/ons/charging_slateback.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn charging_slateback() -> CardIndex {
    card_index("67457ecb-5ff2-4f5d-9039-b9e80f54bba8")
}

/// Charging Slateback ({4}{R} 4/3 Beast):
/// "This creature can't block."
/// "Morph {4}{R}"
#[test]
fn charging_slateback_can_attack_but_cannot_block() {
    let mut e = lk::game(
        SEED,
        &[charging_slateback()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let slateback = lk::obj(&e, lk::P0, charging_slateback());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, slateback), (4, 3));
    assert!(keywords(&e, slateback).contains(KeywordSet::CANT_BLOCK));

    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[bears]);
    assert!(
        !lk::may_block(&offer, slateback, bears),
        "untapped Charging Slateback still cannot block"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[slateback]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);
}

#[test]
fn charging_slateback_morph_can_block_face_down_then_flips_up() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[charging_slateback()],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, charging_slateback());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let slateback = lk::obj(&e, lk::P0, charging_slateback());
    assert!(
        e.state()
            .object(slateback)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, slateback), (2, 2));

    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[bears]);
    assert!(lk::may_block(&offer, slateback, bears));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 4)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: slateback,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    assert!(
        !e.state()
            .object(slateback)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, slateback), (4, 3));
    assert!(keywords(&e, slateback).contains(KeywordSet::CANT_BLOCK));
}
