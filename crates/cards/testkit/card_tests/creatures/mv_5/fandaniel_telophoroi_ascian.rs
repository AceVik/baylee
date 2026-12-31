#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn only_the_opponent_who_declines_loses_life() {
    let last = PlayerId::new(2);
    let mut e = Duel::table(SEED, forest(), 3)
        .at_revision(RULES_REVISION)
        .battlefield(0, &[index::FANDANIEL_TELOPHOROI_ASCIAN])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .battlefield(2, &[index::HILL_GIANT])
        .hand(0, &[index::LIGHTNING_BOLT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    hand_to_graveyard(&mut e, P0, index::LIGHTNING_BOLT);
    let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    assert_eq!(lk::card_choice(&mut e).0, P1);
    lk::choose(&mut e, &[bear]);
    assert_eq!(lk::card_choice(&mut e).0, last);
    assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
    lk::choose(&mut e, &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!((lk::life(&e, P1), lk::life(&e, last)), (20, 18));
}
