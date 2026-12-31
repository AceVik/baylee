#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn chapter_one_holds_the_first_opponents_discard_until_the_last_answer() {
    for (revision, waiting) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Hand)] {
        let last = PlayerId::new(2);
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .hand(0, &[index::THE_LONG_REACH_OF_NIGHT])
            .hand(1, &[index::ISLAND])
            .hand(2, &[index::SWAMP])
            .battlefield(2, &[index::HILL_GIANT])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let card = in_hand(&e, P1, index::ISLAND).unwrap();
        let giant = lk::obj(&e, last, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Black, 4)]);
        cast_with_floating(&mut e, P0, index::THE_LONG_REACH_OF_NIGHT);
        assert_eq!(lk::card_choice(&mut e).0, P1);
        lk::choose(&mut e, &[card]);
        assert_eq!(lk::card_choice(&mut e).0, last);
        assert_eq!(lk::zone_of(&e, card), waiting);
        lk::choose(&mut e, &[]);
        assert_eq!(lk::card_choice(&mut e), (last, vec![giant]));
        assert_eq!(lk::zone_of(&e, card), waiting, "still choosing sacrifices");
        lk::choose(&mut e, &[giant]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
        assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    }
}
