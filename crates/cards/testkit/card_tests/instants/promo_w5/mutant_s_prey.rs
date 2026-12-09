//! `sets/2013/src/dgm/mutant_s_prey.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn mutant_s_prey() -> CardIndex {
    card_index("3836cf33-bd1d-485d-94a2-85ea210ddf7a")
}

/// Mutant's Prey (`3836cf33-bd1d-485d-94a2-85ea210ddf7a`) — {G} Instant:
/// "Target creature you control with a +1/+1 counter on it fights target creature an opponent
/// controls."
#[test]
fn mutant_s_prey_requires_p1p1_counter_and_fights_opposing_creature() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[mutant_s_prey()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Put a +1/+1 counter on Bears (now 3/3); Lions has none.
    {
        let s = e.dev_state_mut(P0).unwrap();
        s.object_mut(bears)
            .unwrap()
            .counters
            .set(CounterKind::P1P1, 1);
        s.refresh_characteristics();
    }
    e.refresh_offer();

    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, mutant_s_prey());

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected first target choice");
    };
    assert!(options.contains(&bears), "Bears has a +1/+1 counter");
    assert!(!options.contains(&lions), "Lions has no +1/+1 counter");
    lk::aim(&mut e, &[bears], &[]);

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected second target choice");
    };
    assert_eq!(
        options,
        vec![giant],
        "second target must be opponent's creature"
    );
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);

    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Graveyard,
        "3/3 dies to Giant's 3 damage"
    );
    assert_eq!(
        lk::zone_of(&e, giant),
        Zone::Graveyard,
        "3/3 dies to Bears's 3 damage"
    );
}
