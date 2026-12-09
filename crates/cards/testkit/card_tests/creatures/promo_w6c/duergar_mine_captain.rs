//! `cards/sets/2008/src/eve/duergar_mine_captain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn duergar_mine_captain() -> CardIndex {
    card_index("3ac276ca-91d5-4c7d-a355-e56c67ac3ba9")
}

#[test]
fn duergar_mine_captain_untaps_to_pump_attacking_creatures_until_eot() {
    let mut e = lk::game(
        SEED,
        &[duergar_mine_captain(), grizzly_bears()],
        &[llanowar_elves()],
        &[],
        &[],
    );
    let captain = lk::obj(&e, lk::P0, duergar_mine_captain());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let their_elf = lk::obj(&e, lk::P1, llanowar_elves());

    let _ = lk::attack(&mut e, &[captain, bear]);
    lk::block(&mut e, &[]);
    assert!(lk::tapped(&e, captain));

    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    activate(&mut e, lk::P0, duergar_mine_captain(), 0);
    lk::settle(&mut e);

    assert!(!lk::tapped(&e, captain), "untap symbol Q untapped Captain");
    assert_eq!(pt(&e, captain), (3, 1));
    assert_eq!(pt(&e, bear), (3, 2));
    assert_eq!(pt(&e, their_elf), (1, 1), "non-attacking creature unbuffed");

    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 14, "3 + 3 combat damage");

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, captain), (2, 1));
    assert_eq!(pt(&e, bear), (2, 2));
}
