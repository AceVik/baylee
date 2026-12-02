//! `csp/lightning_serpent.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn lightning_serpent() -> CardIndex {
    card_index("d07b4bb6-0c8d-44ea-a5b3-eeb6e36f3631")
}

/// Trample, haste; enters with X +1/+0 counters, attacks immediately, and sacrifices
/// itself at the beginning of the end step.
#[test]
fn lightning_serpent_enters_with_x_power_counters_attacks_and_sacrifices_at_end_step() {
    let mut e = lk::game(SEED, &[], &[], &[lightning_serpent()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Red, 1)],
    );
    lk::cast_modal(&mut e, lk::P0, lightning_serpent(), 0, 3, &[], &[]);

    let serpent = lk::obj(&e, lk::P0, lightning_serpent());
    let p1p0 = CounterKind::Plus {
        power: 1,
        toughness: 0,
    };
    assert_eq!(counters_on(&e, serpent, p1p0), 3);
    assert_eq!(pt(&e, serpent), (5, 1));
    assert!(keywords(&e, serpent).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&e, serpent).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[serpent]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);

    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == lk::P0),
    );
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![serpent],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, serpent), Zone::Graveyard);
}
