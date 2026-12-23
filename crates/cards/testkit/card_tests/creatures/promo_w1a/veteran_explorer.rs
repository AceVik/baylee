//! `cards/creatures/promo_w1a/veteran_explorer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn veteran_explorer() -> CardIndex {
    card_index("fa9677d2-1535-4c57-baa8-c0408e15da47")
}

/// Veteran Explorer ({G} 1/1 Human Soldier Scout):
/// "When this creature dies, each player may search their library for up to two
/// basic land cards, put them onto the battlefield, then shuffle."
#[test]
fn veteran_explorer_fetches_up_to_two_basic_lands_untapped_for_each_player() {
    let mut e = lk::game_now(
        SEED,
        &[veteran_explorer()],
        &[],
        &[lightning_bolt(), badlands()],
        &[],
    );
    let explorer = lk::obj(&e, lk::P0, veteran_explorer());
    let nonbasic = in_hand(&e, lk::P0, badlands()).unwrap();
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            nonbasic,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[explorer], &[]);

    // P0 searches first: only basic lands are offered (Badlands is excluded); pick two.
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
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
    assert_eq!((min, max), (0, 2));
    assert!(
        !options.contains(&nonbasic),
        "nonbasic lands cannot be fetched"
    );
    let p0_picks = vec![options[0], options[1]];
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: p0_picks.clone(),
        },
    )
    .unwrap();

    // P1 searches next and picks one basic land ("up to two").
    assert_eq!(lk::until_asked(&mut e), lk::P1);
    lk::yes_no(&mut e, true);
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected P1 search prompt, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P1);
    assert_eq!((min, max), (0, 2));
    let p1_pick = options[0];
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![p1_pick],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    for land in p0_picks {
        let obj = e.state().object(land).unwrap();
        assert_eq!(obj.zone, Zone::Battlefield);
        assert_eq!(obj.controller, lk::P0);
        assert!(!lk::tapped(&e, land));
    }
    let p1_land = e.state().object(p1_pick).unwrap();
    assert_eq!(p1_land.zone, Zone::Battlefield);
    assert_eq!(p1_land.controller, lk::P1);
    assert!(!lk::tapped(&e, p1_pick));
}

/// Below rules revision 6 neither player was asked: both libraries were
/// searched and shuffled.
#[test]
fn veteran_explorer_searched_both_libraries_unasked_before() {
    let board = [veteran_explorer()];
    let mut e = lk::game_at(5, SEED, &board, &[], &[lightning_bolt()], &[]);
    let explorer = lk::obj(&e, lk::P0, veteran_explorer());
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[explorer], &[]);
    for seat in [lk::P0, lk::P1] {
        let order = e.state().zones.list(ZoneLocation::Library(seat)).clone();
        pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
        let Pending::ChooseCards { player, min, .. } = *e.pending() else {
            panic!("the search itself was expected, got {:?}", e.pending());
        };
        assert_eq!((player, min), (seat, 0));
        let objects = vec![];
        e.apply(seat, PlayerAction::ChooseObjects { objects })
            .unwrap();
        assert_ne!(*e.state().zones.list(ZoneLocation::Library(seat)), order);
    }
}
