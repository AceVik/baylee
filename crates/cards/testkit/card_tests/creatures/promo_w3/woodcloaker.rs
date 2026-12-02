//! `cards/creatures/promo_w3/woodcloaker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn woodcloaker() -> CardIndex {
    card_index("92d17a26-bf73-4b62-b826-4cbe913d5c5e")
}

/// Woodcloaker ({5}{G} 3/3 Elf):
/// "Morph {2}{G}{G}"
/// "When this creature is turned face up, target creature gains trample until
/// end of turn."
#[test]
fn woodcloaker_morph_grants_trample_to_target_creature_until_end_of_turn() {
    let mut e = lk::game(
        SEED,
        &[craw_wurm()],
        &[llanowar_elves()],
        &[woodcloaker()],
        &[],
    );
    let wurm = lk::obj(&e, lk::P0, craw_wurm());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());
    assert!(!keywords(&e, wurm).contains(KeywordSet::TRAMPLE));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, woodcloaker());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let cloaker = lk::obj(&e, lk::P0, woodcloaker());
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Green, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: cloaker,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {2}{G}{G}");
    assert!(matches!(e.pending(), Pending::ChooseTargets { .. }));
    lk::aim(&mut e, &[wurm], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(pt(&e, cloaker), (3, 3));
    assert!(keywords(&e, wurm).contains(KeywordSet::TRAMPLE));

    let _offer = lk::attack(&mut e, &[wurm]);
    lk::block(&mut e, &[(opp_elf, wurm)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15, "6/4 trampled 5 over 1/1 Elf");

    // Trample wears off at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, wurm).contains(KeywordSet::TRAMPLE));
}
