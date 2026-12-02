//! `dis/gobhobbler_rats.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn gobhobbler_rats() -> CardIndex {
    card_index("aa254e74-583d-4681-8169-5ac0dbdb10e5")
}

/// Hellbent grants +1/+0 (3/2) and `{B}: Regenerate this creature` only when you
/// have no cards in hand.
#[test]
fn gobhobbler_rats_gains_power_and_regenerate_under_hellbent() {
    let mut e = lk::game(
        SEED,
        &[gobhobbler_rats()],
        &[],
        &[forest()],
        &[lightning_bolt()],
    );
    let rats = lk::obj(&e, lk::P0, gobhobbler_rats());
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);

    assert_eq!(pt(&e, rats), (2, 2));
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        legal.abilities.iter().all(|&(id, _)| id != rats),
        "no regenerate ability while holding a card"
    );

    play_land(&mut e, lk::P0, forest());
    assert_eq!(hand_size(&e, lk::P0), 0);
    assert_eq!(pt(&e, rats), (3, 2));

    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    let regen = legal
        .abilities
        .iter()
        .find(|&&(id, _)| id == rats)
        .map(|&(_, ai)| ai)
        .expect("regenerate granted with empty hand");
    lk::use_ability(&mut e, lk::P0, gobhobbler_rats(), regen, &[], &[]);

    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[rats], &[]);
    assert_eq!(lk::zone_of(&e, rats), Zone::Battlefield);
    assert!(lk::tapped(&e, rats));
    assert_eq!(lk::damage_on(&e, rats), 0);
}
