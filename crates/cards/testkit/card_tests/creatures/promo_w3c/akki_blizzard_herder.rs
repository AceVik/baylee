//! Akki Blizzard-Herder — {1}{R} — Creature — Goblin Shaman (1/1)
//! "When this creature dies, each player sacrifices a land."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn akki_blizzard_herder() -> CardIndex {
    card_index("16fe1f04-9bbf-43a3-ab14-395fdf4a3a43")
}

#[test]
fn akki_blizzard_herder_dies_trigger_forces_each_player_to_sacrifice_a_land() {
    let mut e = lk::game(
        2,
        &[akki_blizzard_herder(), mountain(), plains()],
        &[island(), swamp()],
        &[lightning_bolt()],
        &[],
    );
    let herder = lk::obj(&e, lk::P0, akki_blizzard_herder());
    let p0_mtn = lk::obj(&e, lk::P0, mountain());
    let p1_isl = lk::obj(&e, lk::P1, island());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[herder], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected P0 land sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options.len(), 2);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![p0_mtn],
        },
    )
    .unwrap();

    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected P1 land sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P1);
    assert_eq!(options.len(), 2);
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![p1_isl],
        },
    )
    .unwrap();

    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, mountain()).is_some());
    assert!(on_battlefield(&e, lk::P0, plains()).is_some());
    assert!(in_graveyard(&e, lk::P1, island()).is_some());
    assert!(on_battlefield(&e, lk::P1, swamp()).is_some());
}

#[test]
fn akki_blizzard_herder_skips_player_without_lands() {
    let mut e = lk::game(
        3,
        &[akki_blizzard_herder(), mountain()],
        &[grizzly_bears()],
        &[lightning_bolt()],
        &[],
    );
    let herder = lk::obj(&e, lk::P0, akki_blizzard_herder());
    let p0_mtn = lk::obj(&e, lk::P0, mountain());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[herder], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![p0_mtn],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, mountain()).is_some());
    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_some());
}
