//! `cards/instants/mv_3/ghostly_flicker.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Two creatures that go together see each other go, whichever is named first
/// and although both are back before anyone looks (CR 603.10a).
#[test]
fn the_exiled_demon_sees_the_bears_leave_with_it() {
    for demon_first in [true, false] {
        let mut e = kit::game_now(
            SEED,
            &[index::EXTRACTOR_DEMON, index::GRIZZLY_BEARS],
            &[],
            &[index::GHOSTLY_FLICKER],
            &[],
        );
        let demon = kit::obj(&e, P0, index::EXTRACTOR_DEMON);
        let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
        let mut both = [demon, bears];
        if !demon_first {
            both.reverse();
        }
        kit::float(
            &mut e,
            P0,
            &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
        );
        cast_with_floating(&mut e, P0, index::GHOSTLY_FLICKER);
        kit::aim(&mut e, &both, &[]);
        kit::pass_once(&mut e);
        kit::pass_once(&mut e);
        for id in both {
            assert_eq!(kit::zone_of(&e, id), Zone::Battlefield);
        }
        assert!(
            matches!(e.pending(), Pending::ChooseTargets { .. }),
            "the Demon triggers, got {:?}",
            e.pending()
        );
        kit::aim(&mut e, &[], &[P1]);
        let stack = e.state().zones.list(ZoneLocation::Stack);
        assert_eq!(stack.len(), 1, "once, for the Bears");
    }
}
