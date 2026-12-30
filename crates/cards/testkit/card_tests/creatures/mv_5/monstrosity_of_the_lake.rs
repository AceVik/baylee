#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_creature_already_tapped_gets_a_stun_counter_too() {
    let card = index::MONSTROSITY_OF_THE_LAKE;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[index::HILL_GIANT, index::GRIZZLY_BEARS],
            &[card],
            &[],
        );
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        e.dev_state_mut(P0).unwrap().restore_tapped(bear, true);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 10)]);
        lk::cast_until_asked(&mut e, P0, card);
        lk::may(&mut e, P0, true);
        lk::settle(&mut e);
        assert!(lk::tapped(&e, giant) && lk::tapped(&e, bear));
        assert_eq!(
            counters_on(&e, giant, baylee_cards_dsl::CounterKind::Stun),
            1
        );
        assert_eq!(
            counters_on(&e, bear, baylee_cards_dsl::CounterKind::Stun),
            u16::from(revision >= 9)
        );
    }
}
