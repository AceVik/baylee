//! `cards/sets/2008/src/ala/sedraxis_specter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::Cause;

fn sedraxis_specter() -> CardIndex {
    card_index("eccc1230-df5a-44a0-859b-9e1e0d176dff")
}

#[test]
fn sedraxis_specter_unearths_flies_forces_discard_and_exiles_at_end_step() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[sedraxis_specter()],
        &[plains(), mountain()],
    );
    let card = in_hand(&e, lk::P0, sedraxis_specter()).unwrap();
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            card,
            ZoneLocation::Graveyard(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    activate(&mut e, lk::P0, sedraxis_specter(), 0);
    lk::settle(&mut e);

    let specter = lk::obj(&e, lk::P0, sedraxis_specter());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, specter).contains(KeywordSet::HASTE));
    assert!(keywords(&e, specter).contains(KeywordSet::FLYING));

    let offer = lk::attack(&mut e, &[specter]);
    assert!(!lk::may_block(&offer, bear, specter));
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![options[0]],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P1)).len(), 1);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        1
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::zone_of(&e, specter), Zone::Exile);
}
