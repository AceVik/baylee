//! `crates/cards/sets/2006/src/dis/vigean_hydropon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn vigean_hydropon() -> CardIndex {
    card_index("3eab4c00-a8ae-4912-bee1-68376de700a3")
}

/// Vigean Hydropon ({1}{G}{U} 0/0 Plant Mutant):
/// "Graft 5."
/// "This creature can't attack or block."
#[test]
fn vigean_hydropon_grafts_5_and_cannot_attack_or_block() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[vigean_hydropon(), index::GRIZZLY_BEARS],
        &[],
    );
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Green, 2),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vigean_hydropon(), &[], &[]);
    let hydropon = lk::obj(&e, lk::P0, vigean_hydropon());
    assert_eq!(counters_on(&e, hydropon, CounterKind::P1P1), 5);
    assert_eq!(pt(&e, hydropon), (5, 5));

    // Graft moves 1 counter onto entering Grizzly Bears -> Hydropon 4/4, Bears 3/3.
    cast_with_floating(&mut e, lk::P0, index::GRIZZLY_BEARS);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    assert_eq!(counters_on(&e, hydropon, CounterKind::P1P1), 4);
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);

    // On P1's turn, Hydropon cannot block attacking Hill Giant.
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[giant]);
    assert!(!lk::may_block(&offer, hydropon, giant), "can't block");
    assert!(lk::may_block(&offer, bears, giant));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // On P0's turn, Hydropon cannot attack (Bears can).
    reach_their_main_phase(&mut e, lk::P0);
    let attackers = lk::attackers_offered(&mut e);
    assert!(!attackers.contains(&hydropon), "can't attack");
    assert!(attackers.contains(&bears));
}
