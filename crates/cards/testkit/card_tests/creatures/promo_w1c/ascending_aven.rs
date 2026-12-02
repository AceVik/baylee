//! `cards/creatures/ons/ascending_aven.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ascending_aven() -> CardIndex {
    card_index("67b4a4bc-0b02-4cef-b5c8-41c839eaf0cd")
}

/// Ascending Aven ({2}{U}{U} 3/2 Bird Soldier):
/// "Flying"
/// "This creature can block only creatures with flying."
/// "Morph {2}{U}"
#[test]
fn ascending_aven_flies_and_can_block_only_creatures_with_flying() {
    let mut e = lk::game(
        SEED,
        &[ascending_aven()],
        &[grizzly_bears(), wind_drake()],
        &[],
        &[],
    );
    let aven = lk::obj(&e, lk::P0, ascending_aven());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let drake = lk::obj(&e, lk::P1, wind_drake());

    assert!(keywords(&e, aven).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, aven), (3, 2));

    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[bears, drake]);
    assert!(
        !lk::may_block(&offer, aven, bears),
        "Ascending Aven cannot block non-flying creatures"
    );
    assert!(
        lk::may_block(&offer, aven, drake),
        "Ascending Aven can block creatures with flying"
    );
    lk::block(&mut e, &[(aven, drake)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, wind_drake()).is_some());
    assert_eq!(lk::life(&e, lk::P0), 18);
}

#[test]
fn ascending_aven_morph_can_block_ground_face_down_then_flips_up() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[ascending_aven()],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, ascending_aven());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let aven = lk::obj(&e, lk::P0, ascending_aven());
    assert!(
        e.state()
            .object(aven)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, aven), (2, 2));
    assert!(!keywords(&e, aven).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[bears]);
    assert!(
        lk::may_block(&offer, aven, bears),
        "face-down 2/2 can block ground attackers"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: aven,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    assert!(
        !e.state()
            .object(aven)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, aven), (3, 2));
    assert!(keywords(&e, aven).contains(KeywordSet::FLYING));
}
