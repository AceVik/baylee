#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_second_opponent_sees_the_first_sacrifice_still_in_play() {
    for (revision, waiting) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Battlefield)] {
        let last = PlayerId::new(2);
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .hand(0, &[index::TORMENT_OF_HAILFIRE])
            .battlefield(1, &[index::GRIZZLY_BEARS])
            .hand(2, &[swamp()])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        cast_with_floating(&mut e, P0, index::TORMENT_OF_HAILFIRE);
        lk::drive(&mut e, &[], false, 1);
        lk::go_on(&mut e);
        e.apply(P1, PlayerAction::ChooseMode(0)).unwrap();
        lk::choose(&mut e, &[bear]);
        assert!(matches!(e.pending(),Pending::ChooseCastMode{player,..} if *player==last));
        assert_eq!(lk::zone_of(&e, bear), waiting);
        e.apply(last, PlayerAction::ChooseMode(1)).unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
        assert_eq!((lk::life(&e, P1), lk::life(&e, last)), (20, 17));
    }
}
