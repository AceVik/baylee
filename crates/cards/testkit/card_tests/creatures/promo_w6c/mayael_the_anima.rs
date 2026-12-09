//! `cards/sets/2008/src/ala/mayael_the_anima.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::Cause;

fn mayael_the_anima() -> CardIndex {
    card_index("7f546d54-584d-4bec-8fbb-1ea2f8ab277e")
}

#[test]
fn mayael_looks_at_top_five_and_puts_power_five_or_more_onto_battlefield() {
    let mut e = lk::game(
        SEED,
        &[mayael_the_anima()],
        &[],
        &[serra_angel(), shivan_dragon()],
        &[],
    );
    let angel = in_hand(&e, lk::P0, serra_angel()).unwrap();
    let dragon = in_hand(&e, lk::P0, shivan_dragon()).unwrap();
    {
        let st = e.dev_state_mut(lk::P0).unwrap();
        st.move_object(
            angel,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
        st.move_object(
            dragon,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    }
    e.refresh_offer();
    let lib_before = e.state().zones.list(ZoneLocation::Library(lk::P0)).len();

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
            (ManaColor::White, 4),
        ],
    );
    activate(&mut e, lk::P0, mayael_the_anima(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&dragon));
    assert!(
        !options.contains(&angel),
        "4 power is below Mayael's threshold"
    );

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![dragon],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange { cards, .. } = e.pending().clone() else {
        unreachable!()
    };
    e.apply(lk::P0, PlayerAction::Arrange { piles: vec![cards] })
        .unwrap();
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, shivan_dragon()).is_some());
    assert!(on_battlefield(&e, lk::P0, serra_angel()).is_none());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P0)).len(),
        lib_before - 1
    );
}
