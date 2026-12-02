//! Numai Outcast — {3}{B} — Creature — Human Samurai (1/1)
//! "Bushido 2; {B}, Pay 5 life: Regenerate this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn numai_outcast() -> CardIndex {
    card_index("0319a50f-cbcd-45ab-9630-9e9f1498d23d")
}

#[test]
fn numai_outcast_has_bushido_2_and_regenerates_by_paying_5_life() {
    let mut e = lk::game(
        24,
        &[numai_outcast()],
        &[grizzly_bears()],
        &[],
        &[lightning_bolt()],
    );
    let outcast = lk::obj(&e, lk::P0, numai_outcast());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    lk::use_ability(&mut e, lk::P0, numai_outcast(), 1, &[], &[]);
    assert_eq!(lk::life(&e, lk::P0), 15);

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[outcast], &[]);
    assert!(on_battlefield(&e, lk::P0, numai_outcast()).is_some());
    assert!(lk::tapped(&e, outcast));
    assert_eq!(lk::damage_on(&e, outcast), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[outcast]);
    lk::block(&mut e, &[(bears, outcast)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, outcast), (3, 3));
    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, numai_outcast()).is_some());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
}

#[test]
fn numai_outcast_regenerate_cannot_activate_with_four_life() {
    let mut e = Duel::new(25, forest())
        .battlefield(0, &[numai_outcast()])
        .life(0, 4)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    assert!(!lk::offered(&e, numai_outcast(), lk::P0, 1));
}
