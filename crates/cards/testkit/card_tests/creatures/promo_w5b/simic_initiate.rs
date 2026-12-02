//! `crates/cards/sets/2006/src/dis/simic_initiate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn simic_initiate() -> CardIndex {
    card_index("c7c37369-47f8-4027-a016-a2055307dd24")
}

/// Simic Initiate ({G} 0/0 Human Mutant):
/// "Graft 1 (This creature enters with a +1/+1 counter on it. Whenever another
/// creature enters, you may move a +1/+1 counter from this creature onto it.)"
#[test]
fn simic_initiate_graft_1_moves_counter_or_may_be_declined() {
    for move_counter in [true, false] {
        let mut e = lk::game(
            SEED + u64::from(move_counter),
            &[],
            &[],
            &[simic_initiate(), index::GRIZZLY_BEARS],
            &[],
        );

        lk::float(
            &mut e,
            lk::P0,
            &[(ManaColor::Green, 2), (ManaColor::Colorless, 1)],
        );
        lk::cast_at(&mut e, lk::P0, simic_initiate(), &[], &[]);
        let initiate = lk::obj(&e, lk::P0, simic_initiate());
        assert_eq!(counters_on(&e, initiate, CounterKind::P1P1), 1);
        assert_eq!(pt(&e, initiate), (1, 1));

        cast_with_floating(&mut e, lk::P0, index::GRIZZLY_BEARS);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::yes_no(&mut e, move_counter);
        lk::settle(&mut e);

        let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
        if move_counter {
            assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);
            assert_eq!(pt(&e, bears), (3, 3));
            assert_eq!(
                lk::zone_of(&e, initiate),
                Zone::Graveyard,
                "moving its only counter leaves Initiate 0/0"
            );
        } else {
            assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 0);
            assert_eq!(pt(&e, bears), (2, 2));
            assert_eq!(lk::zone_of(&e, initiate), Zone::Battlefield);
            assert_eq!(counters_on(&e, initiate, CounterKind::P1P1), 1);
        }
    }
}
