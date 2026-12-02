//! `crates/cards/sets/2005/src/rav/lurking_informant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn lurking_informant() -> CardIndex {
    card_index("4ad09b75-6d7a-46c7-95a2-d7f90995fdd1")
}

/// Lurking Informant ({1}{U/B} 1/2 Human Rogue):
/// "{2}, {T}: Look at the top card of target player's library. You may put
/// that card into that player's graveyard."
#[test]
fn lurking_informant_looks_at_top_card_and_optionally_mills_it() {
    for mill in [true, false] {
        let mut e = lk::game(
            SEED + u64::from(mill),
            &[lurking_informant()],
            &[],
            &[],
            &[],
        );
        let top_before = *e
            .state()
            .zones
            .list(ZoneLocation::Library(lk::P1))
            .last()
            .unwrap();
        let lib_before = library_size(&e, lk::P1);

        lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
        activate(&mut e, lk::P0, lurking_informant(), 0);
        lk::aim(&mut e, &[], &[lk::P1]);

        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!(player, lk::P0);
        assert_eq!(min, 0);
        assert!(max >= 1);
        assert_eq!(options, vec![top_before]);

        let choice = if mill { vec![top_before] } else { vec![] };
        e.apply(lk::P0, PlayerAction::ChooseObjects { objects: choice })
            .unwrap();
        lk::settle(&mut e);

        if mill {
            assert_eq!(lk::zone_of(&e, top_before), Zone::Graveyard);
            assert_eq!(library_size(&e, lk::P1), lib_before - 1);
        } else {
            assert_eq!(lk::zone_of(&e, top_before), Zone::Library);
            assert_eq!(library_size(&e, lk::P1), lib_before);
            assert_eq!(
                e.state().zones.list(ZoneLocation::Library(lk::P1)).last(),
                Some(&top_before),
                "declined card stays on top of library"
            );
        }
    }
}
