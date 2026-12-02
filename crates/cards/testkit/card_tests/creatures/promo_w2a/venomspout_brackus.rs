//! `cards/creatures/promo_w2a/venomspout_brackus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn venomspout_brackus() -> CardIndex {
    card_index("e12f00f4-89f2-4d1d-94cf-460945d80a4e")
}

/// Venomspout Brackus ({6}{G} 5/5 Beast):
/// "{1}{G}, {T}: This creature deals 5 damage to target attacking or blocking
/// creature with flying."
/// "Morph {3}{G}{G}"
#[test]
fn venomspout_brackus_deals_5_only_to_attacking_or_blocking_flyers() {
    let mut e = lk::game(
        SEED,
        &[venomspout_brackus()],
        &[air_elemental(), craw_wurm()],
        &[],
        &[],
    );
    let flyer = lk::obj(&e, lk::P1, air_elemental());
    let wurm = lk::obj(&e, lk::P1, craw_wurm());

    // Outside combat, Air Elemental is neither attacking nor blocking.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    assert!(!lk::offered(&e, venomspout_brackus(), lk::P0, 0));

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[flyer, wurm]);
    lk::block(&mut e, &[]);
    lk::pass_once(&mut e);

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    activate(&mut e, lk::P0, venomspout_brackus(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected attacking flyer target, got {:?}", e.pending());
    };
    assert!(options.contains(&flyer));
    assert!(!options.contains(&wurm), "non-flying attacker is illegal");
    lk::aim(&mut e, &[flyer], &[]);
    lk::through_combat(&mut e);

    assert_eq!(
        lk::zone_of(&e, flyer),
        Zone::Graveyard,
        "5 damage killed 4/4 attacking Air Elemental before combat damage"
    );
    assert_eq!(
        lk::life(&e, lk::P0),
        14,
        "only Craw Wurm's 6 damage got through"
    );
}

#[test]
fn venomspout_brackus_morph_casts_face_down_and_turns_face_up_for_3gg() {
    let mut e = lk::game(SEED, &[], &[], &[venomspout_brackus()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, venomspout_brackus());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let brackus = lk::obj(&e, lk::P0, venomspout_brackus());
    assert!(
        e.state()
            .object(brackus)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, brackus), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 5)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: brackus,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {3}{G}{G} turns face up");
    assert_eq!(pt(&e, brackus), (5, 5));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}
