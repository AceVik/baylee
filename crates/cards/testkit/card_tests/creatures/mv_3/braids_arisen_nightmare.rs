#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_opponents_share_the_same_battlefield_when_choosing() {
    for (revision, waiting) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Battlefield)] {
        let last = PlayerId::new(2);
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .battlefield(0, &[index::BRAIDS_ARISEN_NIGHTMARE, index::GRAY_OGRE])
            .battlefield(1, &[index::GRIZZLY_BEARS])
            .battlefield(2, &[index::HILL_GIANT, forest()])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let ogre = lk::obj(&e, P0, index::GRAY_OGRE);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, last, index::HILL_GIANT);
        let before = lk::cards_in_hand(&e, P0);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::yes_no(&mut e, true);
        lk::choose(&mut e, &[ogre]);
        assert_eq!(lk::card_choice(&mut e).0, P1);
        lk::choose(&mut e, &[bear]);
        assert_eq!(lk::card_choice(&mut e), (last, vec![giant]));
        assert_eq!(lk::zone_of(&e, bear), waiting);
        lk::choose(&mut e, &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
        assert_eq!(lk::life(&e, last), 18);
        assert_eq!(lk::cards_in_hand(&e, P0), before + 1);
    }
}
