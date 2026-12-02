//! Jiwari, the Earth Aflame — {3}{R}{R} — Legendary Creature — Spirit (3/3)
//! "{X}{R}, {T}: Jiwari deals X damage to target creature without flying.
//!  Channel — {X}{R}{R}{R}, Discard this card: It deals X damage to each creature
//!  without flying."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn jiwari_the_earth_aflame() -> CardIndex {
    card_index("03199a9e-3a52-42af-8027-50b455a054d4")
}

#[test]
fn jiwari_hits_nonflier_on_bf_and_channels_damage_to_each_nonflier() {
    let mut e = lk::game(
        30,
        &[jiwari_the_earth_aflame()],
        &[grizzly_bears(), wind_drake()],
        &[jiwari_the_earth_aflame()],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let drake = lk::obj(&e, lk::P1, wind_drake());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, jiwari_the_earth_aflame(), 0);
    e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected nonflier target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&bears));
    assert!(!options.contains(&drake));
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());

    let mut e2 = lk::game(
        31,
        &[],
        &[savannah_lions(), scathe_zombies(), wind_drake()],
        &[jiwari_the_earth_aflame()],
        &[],
    );
    lk::float(
        &mut e2,
        lk::P0,
        &[(ManaColor::Red, 3), (ManaColor::Colorless, 2)],
    );
    activate(&mut e2, lk::P0, jiwari_the_earth_aflame(), 1);
    e2.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::settle(&mut e2);

    assert!(in_graveyard(&e2, lk::P0, jiwari_the_earth_aflame()).is_some());
    assert!(in_graveyard(&e2, lk::P1, savannah_lions()).is_some());
    assert!(in_graveyard(&e2, lk::P1, scathe_zombies()).is_some());
    assert!(on_battlefield(&e2, lk::P1, wind_drake()).is_some());
}
