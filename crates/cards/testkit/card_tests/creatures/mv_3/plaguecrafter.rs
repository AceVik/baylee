#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_sacrifices_wait_for_each_other_then_only_the_player_without_one_discards() {
    for (revision, waiting) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Battlefield)] {
        let last = PlayerId::new(2);
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .battlefield(0, &[index::GRIZZLY_BEARS])
            .battlefield(1, &[index::HILL_GIANT])
            .hand(0, &[index::PLAGUECRAFTER])
            .hand(2, &[island(), forest()])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        lk::cast_until_asked(&mut e, P0, index::PLAGUECRAFTER);
        assert_eq!(lk::card_choice(&mut e).0, P0);
        lk::choose(&mut e, &[bear]);
        assert_eq!(lk::card_choice(&mut e).0, P1);
        assert_eq!(lk::zone_of(&e, bear), waiting);
        lk::choose(&mut e, &[giant]);
        let (asked, options) = lk::card_choice(&mut e);
        assert_eq!(asked, last);
        lk::choose(&mut e, &options[..1]);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, last), 1);
        assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
        assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    }
}
