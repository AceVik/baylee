use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_promise_brings_back_a_borrowed_creature_under_your_control() {
    let card = card_index("26c22894-10e5-48f1-a32a-a7f1f3f7e12e");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[index::GRIZZLY_BEARS],
            &[index::ACT_OF_TREASON, index::LIGHTNING_BOLT],
            &[],
        );
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let promise = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        lk::cast_at(&mut e, P0, index::ACT_OF_TREASON, &[bear], &[]);
        lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[bear], &[]);
        assert_eq!(lk::zone_of(&e, bear), Zone::Exile);
        reach_their_main_phase(&mut e, P1);
        assert_eq!(lk::zone_of(&e, promise), Zone::Graveyard);
        assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
        assert_eq!(
            e.state().object(bear).unwrap().controller,
            if revision >= 9 { P0 } else { P1 }
        );
    }
}
