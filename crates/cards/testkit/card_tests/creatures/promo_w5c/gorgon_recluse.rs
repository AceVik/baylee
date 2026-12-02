//! `cards/sets/2006/src/tsp/gorgon_recluse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gorgon_recluse() -> CardIndex {
    card_index("e6c9a699-0468-42f8-aad5-b9d45a3c1d37")
}

#[test]
fn gorgon_recluse_destroys_nonblack_blocker_at_end_of_combat_and_spares_black() {
    let mut e = lk::game(
        SEED,
        &[gorgon_recluse()],
        &[serra_angel(), ravenous_chupacabra()],
        &[],
        &[],
    );
    let gorgon = lk::obj(&e, lk::P0, gorgon_recluse());
    let angel = lk::obj(&e, lk::P1, serra_angel());
    let chup = lk::obj(&e, lk::P1, ravenous_chupacabra());

    // Gorgon blocks P1's 2/2 black Chupacabra -> black creature is not destroyed.
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[chup]);
    lk::block(&mut e, &[(gorgon, chup)]);
    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, gorgon_recluse()).is_some());
    assert!(on_battlefield(&e, lk::P1, ravenous_chupacabra()).is_some());

    // Blocked by nonblack 4/4 Serra Angel -> delayed trigger destroys Angel at end of combat.
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[gorgon]);
    lk::block(&mut e, &[(angel, gorgon)]);
    lk::through_combat(&mut e);
    assert!(
        in_graveyard(&e, lk::P1, serra_angel()).is_some(),
        "nonblack blocker destroyed at end of combat"
    );
}

#[test]
fn gorgon_recluse_casts_via_madness_for_two_black() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[gorgon_recluse(), index::PRYING_EYES],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 6), (ManaColor::Black, 2)]);
    cast_with_floating(&mut e, lk::P0, index::PRYING_EYES);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { min: 2, max: 2, .. })
    });
    let recluse = in_hand(&e, lk::P0, gorgon_recluse()).unwrap();
    let other = e
        .state()
        .zones
        .list(ZoneLocation::Hand(lk::P0))
        .iter()
        .copied()
        .find(|id| *id != recluse)
        .unwrap();
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![recluse, other],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::Madness { card },
                ..
            } if *card == recluse
        )
    });
    assert_eq!(lk::zone_of(&e, recluse), Zone::Exile);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, gorgon_recluse()).is_some());
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "madness cost {{B}}{{B}} paid");
}
