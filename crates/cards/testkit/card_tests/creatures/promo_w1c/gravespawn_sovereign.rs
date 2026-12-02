//! `cards/creatures/ons/gravespawn_sovereign.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gravespawn_sovereign() -> CardIndex {
    card_index("4235c99b-50de-4190-8938-3ce5ec5c5248")
}

/// Gravespawn Sovereign ({4}{B}{B} 3/3 Zombie):
/// "Tap five untapped Zombies you control: Put target creature card from a
/// graveyard onto the battlefield under your control."
#[test]
fn gravespawn_sovereign_taps_five_zombies_to_reanimate_from_opponent_graveyard() {
    let mut e = lk::game(
        SEED,
        &[
            gravespawn_sovereign(),
            scathe_zombies(),
            scathe_zombies(),
            scathe_zombies(),
        ],
        &[scathe_zombies()],
        &[scathe_zombies()],
        &[index::HILL_GIANT, index::SHOCK],
    );
    let p1_zombie = lk::obj(&e, lk::P1, scathe_zombies());
    let giant = hand_to_graveyard(&mut e, lk::P1, index::HILL_GIANT);
    let shock = hand_to_graveyard(&mut e, lk::P1, index::SHOCK);

    assert!(
        !lk::offered(&e, gravespawn_sovereign(), lk::P0, 0),
        "four controlled Zombies are not enough even with an opponent's Zombie"
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, scathe_zombies());
    lk::settle(&mut e);

    assert!(lk::offered(&e, gravespawn_sovereign(), lk::P0, 0));
    activate(&mut e, lk::P0, gravespawn_sovereign(), 0);

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!(
            "expected creature card target prompt, got {:?}",
            e.pending()
        );
    };
    assert!(options.contains(&giant));
    assert!(!options.contains(&shock));
    lk::aim(&mut e, &[giant], &[]);

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected Zombie tap cost prompt, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (5, 5));
    assert_eq!(options.len(), 5);
    assert!(!options.contains(&p1_zombie));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: options.clone(),
        },
    )
    .unwrap();
    lk::settle(&mut e);

    for zombie in options {
        assert!(lk::tapped(&e, zombie));
    }
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
    assert_eq!(e.state().object(giant).unwrap().controller, lk::P0);
}
