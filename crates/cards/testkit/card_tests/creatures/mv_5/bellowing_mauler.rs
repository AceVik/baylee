#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_first_creature_stays_until_the_opponent_declines() {
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[index::BELLOWING_MAULER, index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    assert_eq!(lk::card_choice(&mut e).0, P0);
    lk::choose(&mut e, &[bear]);
    assert_eq!(lk::card_choice(&mut e).0, P1);
    assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
    lk::choose(&mut e, &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 16));
}

#[test]
fn the_middle_player_leaves_before_paying() {
    let last = PlayerId::new(2);
    let mut e = Duel::table(SEED, forest(), 3)
        .at_revision(RULES_REVISION)
        .battlefield(0, &[index::BELLOWING_MAULER, index::GRIZZLY_BEARS])
        .battlefield(1, &[index::GRAY_OGRE])
        .battlefield(2, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, last, index::HILL_GIANT);
    assert_eq!(lk::card_choice(&mut e).0, P0);
    lk::choose(&mut e, &[bear]);
    assert_eq!(lk::card_choice(&mut e).0, P1);
    e.apply(P1, PlayerAction::Concede).unwrap();
    assert_eq!(lk::card_choice(&mut e), (last, vec![giant]));
    assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
    lk::choose(&mut e, &[giant]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
}
