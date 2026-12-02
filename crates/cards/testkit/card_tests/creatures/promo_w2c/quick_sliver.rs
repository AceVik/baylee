//! `cards/creatures/lgn/quick_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::turn::Step;

fn quick_sliver() -> CardIndex {
    card_index("530a5740-041c-42df-8fe0-fcea87258038")
}

/// Quick Sliver ({1}{G} 1/1 Sliver):
/// "Flash"
/// "Any player may cast Sliver spells as though they had flash."
#[test]
fn quick_sliver_grants_flash_to_sliver_spells_for_both_players() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[quick_sliver(), muscle_sliver()],
        &[muscle_sliver()],
    );

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    assert!(!lk::castable(&e, lk::P0, muscle_sliver()));
    assert!(lk::castable(&e, lk::P0, quick_sliver()));

    cast_with_floating(&mut e, lk::P0, quick_sliver());
    lk::settle(&mut e);
    lk::pass_once(&mut e);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    assert!(lk::castable(&e, lk::P0, muscle_sliver()));

    cast_with_floating(&mut e, lk::P0, muscle_sliver());
    lk::settle(&mut e);

    let quick = lk::obj(&e, lk::P0, quick_sliver());
    assert_eq!(pt(&e, quick), (2, 2));

    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::End
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    assert!(lk::castable(&e, lk::P1, muscle_sliver()));
    cast_with_floating(&mut e, lk::P1, muscle_sliver());
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P1, muscle_sliver()).is_some());
}
