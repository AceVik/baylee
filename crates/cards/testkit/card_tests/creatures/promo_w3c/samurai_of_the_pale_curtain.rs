//! Samurai of the Pale Curtain — {W}{W} — Creature — Fox Samurai (2/2)
//! "Bushido 1; If a permanent would be put into a graveyard from the battlefield,
//!  exile it instead."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn samurai_of_the_pale_curtain() -> CardIndex {
    card_index("6df6e834-1917-4bf4-b0b7-09834bf90fb2")
}

#[test]
fn samurai_of_the_pale_curtain_has_bushido_1_and_exiles_dying_permanents_only() {
    let mut e = lk::game(
        39,
        &[samurai_of_the_pale_curtain()],
        &[savannah_lions(), scathe_zombies()],
        &[lightning_bolt(), lightning_bolt()],
        &[],
    );
    let samurai = lk::obj(&e, lk::P0, samurai_of_the_pale_curtain());
    let lions = lk::obj(&e, lk::P1, savannah_lions());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[lions], &[]);
    assert_eq!(lk::zone_of(&e, lions), Zone::Exile);
    assert!(in_graveyard(&e, lk::P1, savannah_lions()).is_none());
    assert!(in_graveyard(&e, lk::P0, lightning_bolt()).is_some());

    let _ = lk::attack(&mut e, &[samurai]);
    lk::block(&mut e, &[(zombies, samurai)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, samurai), (3, 3));
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, zombies), Zone::Exile);
    assert!(on_battlefield(&e, lk::P0, samurai_of_the_pale_curtain()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[samurai], &[]);
    assert_eq!(lk::zone_of(&e, samurai), Zone::Exile);
}
