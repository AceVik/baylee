//! `csp/survivor_of_the_unseen.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_engine::turn::Step;

fn survivor_of_the_unseen() -> CardIndex {
    card_index("ea96c8c6-b77b-4fc0-8b11-6b31e1ed9554")
}

/// Cumulative upkeep `{2}` adds age counters; `{T}` draws two cards then puts a
/// card from your hand on top of your library.
#[test]
fn survivor_of_the_unseen_cumulative_upkeep_and_draw_two_put_one_on_top() {
    let mut e = lk::game(SEED, &[], &[], &[survivor_of_the_unseen()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Blue, 1)],
    );
    lk::cast_at(&mut e, lk::P0, survivor_of_the_unseen(), &[], &[]);
    let surv = lk::obj(&e, lk::P0, survivor_of_the_unseen());

    // First upkeep: 1 age counter, pay {2}.
    let t = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > t
            && e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && !stack_is_empty(e)
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!(counters_on(&e, surv, counters::AGE), 1);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    reach_main_phase(&mut e, lk::P0);
    let hand_before = hand_size(&e, lk::P0);
    let lib_before = library_size(&e, lk::P0);

    activate(&mut e, lk::P0, survivor_of_the_unseen(), 1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == lk::P0),
    );
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected PutBackOnTop choice");
    };
    let put_back = options[0];
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![put_back],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(hand_size(&e, lk::P0), hand_before + 1);
    assert_eq!(library_size(&e, lk::P0), lib_before - 1);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P0)).last(),
        Some(&put_back)
    );

    // Second upkeep: 2 age counters, decline {4} -> sacrificed.
    let t = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > t
            && e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    assert_eq!(counters_on(&e, surv, counters::AGE), 2);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, surv), Zone::Graveyard);
}
