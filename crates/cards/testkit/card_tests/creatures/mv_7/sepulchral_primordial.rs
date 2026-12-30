#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn may_reanimate_only_one_of_two_legal_targets() {
    let other = PlayerId::new(2);
    let card = index::SEPULCHRAL_PRIMORDIAL;
    for (revision, leave, both) in [
        (8, false, true),
        (RULES_REVISION, false, false),
        (RULES_REVISION, true, false),
        (RULES_REVISION, false, true),
    ] {
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .hand(0, &[card])
            .hand(1, &[index::GRIZZLY_BEARS])
            .hand(2, &[index::GRIZZLY_BEARS])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let first = lk::into_graveyard(&mut e, P1, index::GRIZZLY_BEARS);
        let last = lk::into_graveyard(&mut e, other, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Black, 7)]);
        lk::cast_until_asked(&mut e, P0, card);
        lk::aim(&mut e, &[first], &[]);
        lk::aim(&mut e, &[last], &[]);
        lk::go_on(&mut e);
        if revision >= 9 {
            assert!(
                matches!(e.pending(),Pending::ChooseCards{min:0,max:2,options,..} if options.contains(&first) && options.contains(&last)),
                "{:?}",
                e.pending()
            );
            if leave {
                e.apply(P1, PlayerAction::Concede).unwrap();
                assert!(
                    matches!(e.pending(),Pending::ChooseCards{min:0,max:1,options,..} if options==&[last])
                );
            }
            if both {
                lk::choose(&mut e, &[first, last]);
            } else {
                lk::choose(&mut e, &[last]);
            }
        } else {
            lk::may(&mut e, P0, true);
        }
        lk::settle(&mut e);
        if !leave {
            assert_eq!(
                lk::zone_of(&e, first),
                if both {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(lk::zone_of(&e, last), Zone::Battlefield);
        assert_eq!(e.state().object(last).unwrap().controller, P0);
    }
}
