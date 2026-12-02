//! `cards/creatures/promo_w2a/hystrodon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn hystrodon() -> CardIndex {
    card_index("17191fa9-e956-4f46-b541-465790125b6b")
}

/// Hystrodon ({4}{G} 3/4 Trample Beast):
/// "Whenever this creature deals combat damage to a player, you may draw a card."
/// "Morph {1}{G}{G}"
#[test]
fn hystrodon_tramples_over_blocker_and_draws_when_accepted() {
    let mut e = lk::game(SEED, &[hystrodon()], &[llanowar_elves()], &[], &[]);
    let hystro = lk::obj(&e, lk::P0, hystrodon());
    let elf = lk::obj(&e, lk::P1, llanowar_elves());
    assert!(keywords(&e, hystro).contains(KeywordSet::TRAMPLE));
    let hand_before = hand_size(&e, lk::P0);

    let _ = lk::attack(&mut e, &[hystro]);
    lk::block(&mut e, &[(elf, hystro)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, elf), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 18, "2 excess trample damage hit P1");
    assert_eq!(
        hand_size(&e, lk::P0),
        hand_before + 1,
        "accepted optional draw"
    );
}

#[test]
fn hystrodon_morph_turns_face_up_and_may_decline_draw() {
    let mut e = lk::game(SEED, &[], &[], &[hystrodon()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, hystrodon());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let hystro = lk::obj(&e, lk::P0, hystrodon());
    assert!(
        e.state()
            .object(hystro)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, hystro), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: hystro,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {1}{G}{G} turns face up");
    assert!(
        !e.state()
            .object(hystro)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, hystro), (3, 4));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let hand_before = hand_size(&e, lk::P0);
    let _ = lk::attack(&mut e, &[hystro]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(hand_size(&e, lk::P0), hand_before, "declined optional draw");
}
