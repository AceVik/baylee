//! `cards/2021-q4/src/vow/supernatural_rescue.rs`, played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

fn supernatural_rescue() -> CardIndex {
    card_index("a77510ef-baf0-4cc5-b659-6aaaed0b02f4")
}

/// "Enchant creature **you control**": an opponent's creature is no target.
/// Below rules revision 6 it was one. Then the rest of the card: "When you cast
/// this spell, tap up to two target creatures you don't control" and "Enchanted
/// creature gets +1/+2."
#[test]
fn it_enchants_only_your_own_creature_and_taps_theirs() {
    let cast = |revision: u16| {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS, index::LLANOWAR_ELVES],
            &[index::HILL_GIANT],
            &[supernatural_rescue()],
            &[],
        );
        lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
        cast_with_floating(&mut e, P0, supernatural_rescue());
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            panic!("the Aura asks what it enchants, got {:?}", e.pending())
        };
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        assert!(options.contains(&bears));
        (e, bears, giant, options.contains(&giant))
    };

    let (_, _, _, offered) = cast(5);
    assert!(offered, "a recorded game keeps its offer");

    let (mut e, bears, giant, offered) = cast(6);
    assert!(!offered);
    lk::aim(&mut e, &[bears], &[]);
    let options = pass_until_targets(&mut e, P0);
    assert_eq!(options, [giant], "only creatures you don't control");
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, giant));
    assert_eq!(pt(&e, bears), (3, 4));
}
