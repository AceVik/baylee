//! `sets/2013/src/gtc/burst_of_strength.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

fn burst_of_strength() -> CardIndex {
    card_index("1ab592fa-adfb-4879-af6c-0204eab323fb")
}

/// Burst of Strength (`1ab592fa-adfb-4879-af6c-0204eab323fb`) — {G} Instant:
/// "Put a +1/+1 counter on target creature and untap it."
#[test]
fn burst_of_strength_adds_counter_and_untaps_tapped_creature() {
    let mut e = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES],
        &[],
        &[burst_of_strength()],
        &[],
    );
    let elves = lk::obj(&e, P0, index::LLANOWAR_ELVES);

    // Tap Elves for {G}, then spend that {G} to untap it with a +1/+1 counter.
    lk::use_ability(&mut e, P0, index::LLANOWAR_ELVES, 0, &[], &[]);
    assert!(lk::tapped(&e, elves));

    lk::cast_at(&mut e, P0, burst_of_strength(), &[elves], &[]);
    assert!(!lk::tapped(&e, elves), "creature untapped");
    let obj = e.state().object(elves).unwrap();
    assert_eq!(obj.counters.get(CounterKind::P1P1), 1);
    assert_eq!(
        (obj.characteristics().power, obj.characteristics().toughness),
        (Some(2), Some(2))
    );
}
