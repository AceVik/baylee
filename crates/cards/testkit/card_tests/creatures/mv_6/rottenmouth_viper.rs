#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn every_opponent_chooses_before_any_card_is_discarded() {
    for (revision, waiting) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Hand)] {
        let last = PlayerId::new(2);
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .hand(0, &[index::ROTTENMOUTH_VIPER])
            .hand(1, &[swamp()])
            .hand(2, &[island()])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let card = in_hand(&e, P1, swamp()).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Black, 6)]);
        cast_with_floating(&mut e, P0, index::ROTTENMOUTH_VIPER);
        lk::drive(&mut e, &[], false, 0);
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
        assert_eq!((lk::life(&e, P1), lk::life(&e, last)), (20, 16));
    }
}
