//! `crates/cards/sets/2002/src/jud/forcemage_advocate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn forcemage_advocate() -> CardIndex {
    card_index("c8c5cd28-4f27-424d-92bc-e7d6f15a5f9f")
}

/// Forcemage Advocate ({1}{G} 2/1 Centaur Shaman):
/// "{T}: Return target card from an opponent's graveyard to their hand.
/// Put a +1/+1 counter on target creature."
#[test]
fn forcemage_advocate_returns_opponents_graveyard_card_and_puts_counter_on_creature() {
    // With only your own graveyard populated and opponent's empty, ability is not offered.
    let mut e_empty = lk::game(
        SEED,
        &[forcemage_advocate(), index::GRIZZLY_BEARS],
        &[],
        &[],
        &[],
    );
    seed_graveyard(&mut e_empty, lk::P0, 1);
    assert!(
        !lk::offered(&e_empty, forcemage_advocate(), lk::P0, 0),
        "cannot activate without a card in an opponent's graveyard"
    );

    // With cards in both graveyards: first target is restricted to opponent's graveyard,
    // returns it to opponent's hand, and puts a +1/+1 counter on the second target creature.
    let mut e = lk::game(
        SEED,
        &[forcemage_advocate(), index::GRIZZLY_BEARS],
        &[],
        &[],
        &[],
    );
    seed_graveyard(&mut e, lk::P0, 1);
    seed_graveyard(&mut e, lk::P1, 1);
    let advocate = lk::obj(&e, lk::P0, forcemage_advocate());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let p0_gy_card = e.state().zones.list(ZoneLocation::Graveyard(lk::P0))[0];
    let p1_gy_card = e.state().zones.list(ZoneLocation::Graveyard(lk::P1))[0];

    activate(&mut e, lk::P0, forcemage_advocate(), 0);
    let Pending::ChooseTargets {
        options: gy_opts, ..
    } = e.pending().clone()
    else {
        panic!(
            "expected first target (opponent graveyard card), got {:?}",
            e.pending()
        );
    };
    assert!(gy_opts.contains(&p1_gy_card));
    assert!(
        !gy_opts.contains(&p0_gy_card),
        "cannot target a card in your own graveyard"
    );
    lk::aim(&mut e, &[p1_gy_card], &[]);

    let Pending::ChooseTargets {
        options: crea_opts, ..
    } = e.pending().clone()
    else {
        panic!("expected second target (creature), got {:?}", e.pending());
    };
    assert!(crea_opts.contains(&bears));
    assert!(crea_opts.contains(&advocate));
    lk::aim(&mut e, &[bears], &[]);
    assert!(lk::tapped(&e, advocate));
    lk::settle(&mut e);

    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        0
    );
    assert_eq!(hand_size(&e, lk::P1), 1, "returned to opponent's hand");
    assert_eq!(hand_size(&e, lk::P0), 0, "not returned to your hand");
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, bears), (3, 3));
    assert_eq!(counters_on(&e, advocate, CounterKind::P1P1), 0);
}
