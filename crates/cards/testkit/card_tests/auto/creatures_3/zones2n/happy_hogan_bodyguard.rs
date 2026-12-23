//! Happy Hogan, Bodyguard (MSC), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "Vigilance. When Happy Hogan enters, the owner of target creature an opponent
/// controls puts it into their library second from the top or on the bottom."
#[test]
fn happy_hogan_lets_the_owner_choose_the_place() {
    for second in [true, false] {
        let mut e = kit::table_now(
            SEED,
            &[
                (&[index::HILL_GIANT], &[index::HAPPY_HOGAN_BODYGUARD]),
                (&[index::GRIZZLY_BEARS], &[]),
            ],
        );
        let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
        let top = lk::top_of(&e, lk::P1, 1)[0];
        let hogan = kit::cast_rich(&mut e, lk::P0, index::HAPPY_HOGAN_BODYGUARD);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            unreachable!()
        };
        assert_eq!(*options, [bears], "an opponent's creature");
        lk::aim(&mut e, &[bears], &[]);
        assert_eq!(kit::answer_offer(&mut e, second), (lk::P1, vec![]));
        lk::settle(&mut e);
        if second {
            assert_eq!(lk::top_of(&e, lk::P1, 2), [top, bears]);
        } else {
            assert_eq!(kit::library(&e, lk::P1)[0], bears);
        }
        assert!(keywords(&e, hogan).contains(KeywordSet::VIGILANCE));
    }
}
