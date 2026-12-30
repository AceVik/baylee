#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_counters_have_moved_before_anyone_receives_priority() {
    use baylee_cards_dsl::CounterKind;
    let card = index::THIEF_OF_BLOOD;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[index::GRIZZLY_BEARS], &[card], &[]);
        let thief = in_hand(&e, P0, card).unwrap();
        let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::set_counters(&mut e, bears, CounterKind::P1P1, 3);
        lk::float(&mut e, P0, &[(ManaColor::Black, 6)]);
        cast_with_floating(&mut e, P0, card);
        pass_until(&mut e, |e| {
            lk::zone_of(e, thief) == Zone::Battlefield
                && matches!(e.pending(), Pending::Priority { .. })
        });
        assert_eq!(
            counters_on(&e, thief, CounterKind::P1P1),
            if revision >= 9 { 3 } else { 0 }
        );
        assert_eq!(
            counters_on(&e, bears, CounterKind::P1P1),
            if revision >= 9 { 0 } else { 3 }
        );
        lk::settle(&mut e);
        assert_eq!(power_of(&e, thief), Some(4));
    }
}
