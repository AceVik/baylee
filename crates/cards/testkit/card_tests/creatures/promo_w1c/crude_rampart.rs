//! `cards/creatures/ons/crude_rampart.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn crude_rampart() -> CardIndex {
    card_index("c9823e5f-d0f8-4d28-8b3b-55f94ea9d76f")
}

/// Crude Rampart ({3}{W} 4/5 Wall):
/// "Defender"
/// "Morph {4}{W}"
#[test]
fn crude_rampart_has_defender_and_cannot_attack() {
    let mut e = lk::game(SEED, &[crude_rampart()], &[], &[], &[]);
    let rampart = lk::obj(&e, lk::P0, crude_rampart());

    assert_eq!(pt(&e, rampart), (4, 5));
    assert!(keywords(&e, rampart).contains(KeywordSet::DEFENDER));
    assert!(!lk::attackers_offered(&mut e).contains(&rampart));
}

#[test]
fn crude_rampart_morph_attacks_face_down_then_flips_into_defender() {
    let mut e = lk::game(SEED, &[], &[], &[crude_rampart()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, crude_rampart());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let rampart = lk::obj(&e, lk::P0, crude_rampart());
    assert!(
        e.state()
            .object(rampart)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, rampart), (2, 2));
    assert!(!keywords(&e, rampart).contains(KeywordSet::DEFENDER));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let _ = lk::attack(&mut e, &[rampart]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 4)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: rampart,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    assert!(
        !e.state()
            .object(rampart)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, rampart), (4, 5));
    assert!(keywords(&e, rampart).contains(KeywordSet::DEFENDER));
    assert!(!lk::attackers_offered(&mut e).contains(&rampart));
}
