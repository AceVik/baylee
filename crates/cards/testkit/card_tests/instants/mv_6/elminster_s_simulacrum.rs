use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn copies_from_two_opponents_share_one_food() {
    let card = card_index("3bb32408-81d3-4d0c-8674-1a1c5e3feb3b");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .battlefield(0, &[index::PEREGRIN_TOOK])
            .battlefield(1, &[index::GRIZZLY_BEARS])
            .battlefield(2, &[index::GRAY_OGRE])
            .hand(0, &[card])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let ogre = lk::obj(&e, PlayerId::new(2), index::GRAY_OGRE);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
        cast_with_floating(&mut e, P0, card);
        lk::aim(&mut e, &[bear], &[]);
        lk::aim(&mut e, &[ogre], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::foods(&e, P0), food);
        assert_eq!(tokens_of(&e, P0).len(), 2 + food);
    }
}
