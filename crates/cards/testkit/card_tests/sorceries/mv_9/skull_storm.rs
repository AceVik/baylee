#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_opponent_without_a_creature_loses_half_after_the_sacrifices() {
    for (revision, waiting) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Battlefield)] {
        let next = PlayerId::new(2);
        let last = PlayerId::new(3);
        let mut e = Duel::table(SEED, forest(), 4)
            .at_revision(revision)
            .battlefield(1, &[index::GRIZZLY_BEARS])
            .battlefield(2, &[index::HILL_GIANT])
            .hand(0, &[index::SKULL_STORM])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, next, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Black, 9)]);
        lk::cast_until_asked(&mut e, P0, index::SKULL_STORM);
        assert_eq!(lk::card_choice(&mut e).0, P1);
        lk::choose(&mut e, &[bear]);
        assert_eq!(lk::card_choice(&mut e).0, next);
        assert_eq!(lk::zone_of(&e, bear), waiting);
        lk::choose(&mut e, &[giant]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
        assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
        assert_eq!((lk::life(&e, P1), lk::life(&e, last)), (20, 10));
    }
}
