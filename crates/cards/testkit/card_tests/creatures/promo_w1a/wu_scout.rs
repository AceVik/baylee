//! `cards/creatures/promo_w1a/wu_scout.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn wu_scout() -> CardIndex {
    card_index("ef577d7d-7a24-4bd3-b86b-f69e37bb2ce7")
}

/// Wu Scout ({1}{U} 1/1 Human Soldier Scout):
/// "Horsemanship (This creature can't be blocked except by creatures with
/// horsemanship.)
/// When this creature enters, look at target opponent's hand."
#[test]
fn wu_scout_has_horsemanship_and_looks_at_target_opponents_hand_on_entry() {
    let mut e = lk::game(
        SEED,
        &[island(), island()],
        &[air_elemental(), index::SHU_CAVALRY],
        &[wu_scout()],
        &[mountain(), sol_ring()],
    );
    let elemental = lk::obj(&e, lk::P1, air_elemental());
    let cavalry = lk::obj(&e, lk::P1, index::SHU_CAVALRY);
    let p1_hand = e.state().zones.list(ZoneLocation::Hand(lk::P1)).clone();

    cast_from_hand(&mut e, lk::P0, wu_scout());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player_options, vec![lk::P1]);
    lk::aim(&mut e, &[], &[lk::P1]);

    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::LookAtHand,
                ..
            }
        )
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options, p1_hand);
    assert_eq!((min, max), (0, 0));
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e);

    let scout = lk::obj(&e, lk::P0, wu_scout());
    assert!(keywords(&e, scout).contains(KeywordSet::HORSEMANSHIP));

    // Next turn, attack with Wu Scout: Flying cannot block it, Horsemanship can.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[scout]);
    assert!(
        !lk::may_block(&offer, elemental, scout),
        "creatures without horsemanship cannot block Wu Scout"
    );
    assert!(
        lk::may_block(&offer, cavalry, scout),
        "creatures with horsemanship can block Wu Scout"
    );
}
