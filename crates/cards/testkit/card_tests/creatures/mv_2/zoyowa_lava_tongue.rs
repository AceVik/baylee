#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn zoyowa_waits_for_both_opponents_before_taking_a_payment() {
    for (revision, waiting) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Hand)] {
        let last = PlayerId::new(2);
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .battlefield(0, &[index::ZOYOWA_LAVA_TONGUE])
            .hand(0, &[forest()])
            .hand(1, &[swamp()])
            .battlefield(2, &[index::HILL_GIANT])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        hand_to_graveyard(&mut e, P0, forest());
        let card = in_hand(&e, P1, swamp()).unwrap();
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        e.apply(P1, PlayerAction::ChooseMode(0)).unwrap();
        lk::choose(&mut e, &[card]);
        assert!(matches!(e.pending(),Pending::ChooseCastMode{player,..} if *player==last));
        assert_eq!(lk::zone_of(&e, card), waiting);
        e.apply(last, PlayerAction::ChooseMode(1)).unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
        assert_eq!((lk::life(&e, P1), lk::life(&e, last)), (20, 17));
    }
}
