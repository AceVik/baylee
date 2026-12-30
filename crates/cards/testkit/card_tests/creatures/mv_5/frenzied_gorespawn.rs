use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn goad_needs_a_target_for_each_opponent_who_has_one() {
    let card = card_index("197809b7-1ddb-4329-8d82-7651696538a8");
    for revision in [8, RULES_REVISION] {
        let mut e = Duel::table(SEED, forest(), 3)
            .battlefield(1, &[index::GRIZZLY_BEARS])
            .hand(0, &[card])
            .at_revision(revision)
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Red, 4), (ManaColor::Black, 1)]);
        lk::cast_until_asked(&mut e, P0, card);
        let Pending::ChooseTargets {
            min, max, options, ..
        } = e.pending()
        else {
            panic!("{:?}", e.pending())
        };
        assert_eq!(options, &[bear]);
        assert_eq!((*min, *max), (u32::from(revision >= 9), 1));
        lk::aim(&mut e, &[bear], &[]);
        lk::settle(&mut e);
        pass_until(
            &mut e,
            |e| matches!(e.pending(),Pending::ChooseAttackers{player,..} if *player==P1),
        );
        assert!(
            e.apply(P1, PlayerAction::DeclareAttackers { attackers: vec![] })
                .is_err()
        );
    }
}
