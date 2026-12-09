//! `sets/2013/src/gtc/hindervines.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn hindervines() -> CardIndex {
    card_index("8d13fabc-1e0f-41f2-8873-9f44b68f7e43")
}

/// Hindervines (`8d13fabc-1e0f-41f2-8873-9f44b68f7e43`) — {2}{G} Instant:
/// "Prevent all combat damage that would be dealt this turn by creatures with no +1/+1 counters
/// on them."
#[test]
fn hindervines_prevents_combat_damage_only_from_creatures_without_p1p1_counters() {
    let mut e = lk::game(
        SEED,
        &[
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::PRODIGAL_SORCERER,
        ],
        &[],
        &[hindervines()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);

    // Give Bears a +1/+1 counter so it becomes 3/3; Giant (3/3) and Sorcerer (1/1) have none.
    {
        let s = e.dev_state_mut(P0).unwrap();
        s.object_mut(bears)
            .unwrap()
            .counters
            .set(CounterKind::P1P1, 1);
        s.refresh_characteristics();
    }
    e.refresh_offer();

    lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    lk::cast_at(&mut e, P0, hindervines(), &[], &[]);

    // Attack with both Bears (with counter) and Giant (no counter): only Bears deals 3 damage.
    lk::attack(&mut e, &[bears, giant]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, P1),
        17,
        "only creature with +1/+1 counter dealt combat damage"
    );

    // Noncombat damage from an uncountered Prodigal Sorcerer is NOT prevented.
    lk::use_ability(&mut e, P0, index::PRODIGAL_SORCERER, 0, &[], &[P1]);
    assert_eq!(
        lk::life(&e, P1),
        16,
        "noncombat damage is unaffected by Hindervines"
    );
}
