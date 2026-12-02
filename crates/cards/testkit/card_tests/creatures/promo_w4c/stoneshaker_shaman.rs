//! Stoneshaker Shaman — {2}{R} — Creature — Human Shaman (1/1)
//! "At the beginning of each player's end step, that player sacrifices an untapped land
//!  of their choice."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn stoneshaker_shaman() -> CardIndex {
    card_index("5458689c-48e0-48b6-bda8-048fa4718734")
}

#[test]
fn stoneshaker_shaman_makes_each_player_sacrifice_an_untapped_land_at_end_step() {
    let mut e = lk::game(
        43,
        &[stoneshaker_shaman(), mountain(), plains()],
        &[island()],
        &[],
        &[],
    );
    let mtn = lk::obj(&e, lk::P0, mountain());
    let pln = lk::obj(&e, lk::P0, plains());
    let isl = lk::obj(&e, lk::P1, island());

    activate(&mut e, lk::P0, mountain(), 0);
    assert!(lk::tapped(&e, mtn));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected P0 untapped land sacrifice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options, vec![pln]);
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![pln] })
        .unwrap();
    assert!(in_graveyard(&e, lk::P0, plains()).is_some());
    assert!(on_battlefield(&e, lk::P0, mountain()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected P1 untapped land sacrifice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P1);
    assert_eq!(options, vec![isl]);
    e.apply(lk::P1, PlayerAction::ChooseObjects { objects: vec![isl] })
        .unwrap();
    reach_their_main_phase(&mut e, lk::P0);

    assert!(in_graveyard(&e, lk::P1, island()).is_some());
}
