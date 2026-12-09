//! `cards/sets/2006/src/gpt/yore_tiller_nephilim.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn yore_tiller_nephilim() -> CardIndex {
    card_index("7e9d61d3-6ba7-45ac-a55c-a2f36595c5d2")
}

#[test]
fn yore_tiller_nephilim_reanimates_tapped_and_attacking_on_attack() {
    let mut e = lk::game(
        SEED,
        &[yore_tiller_nephilim(), serra_angel(), index::CARRION_FEEDER],
        &[],
        &[plains()],
        &[],
    );
    let angel_card = lk::obj(&e, lk::P0, serra_angel());
    let neph = lk::obj(&e, lk::P0, yore_tiller_nephilim());

    // Sacrifice Serra Angel to put a creature card into P0's graveyard.
    activate(&mut e, lk::P0, index::CARRION_FEEDER, 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![angel_card],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, serra_angel()).is_some());

    lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(neph, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&angel_card));
    lk::aim(&mut e, &[angel_card], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    let returned = on_battlefield(&e, lk::P0, serra_angel()).unwrap();
    assert!(lk::tapped(&e, returned));
    assert!(e.state().combat.is_attacking(returned));

    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 14, "2 from Nephilim + 4 from Angel");
}
