//! `sets/2013/src/ddl/destructive_revelry.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn destructive_revelry() -> CardIndex {
    card_index("7165fade-ea96-4026-bc80-620729b8f70c")
}

/// Destructive Revelry (`7165fade-ea96-4026-bc80-620729b8f70c`) — {R}{G} Instant:
/// "Destroy target artifact or enchantment. Destructive Revelry deals 2 damage to that
/// permanent's controller."
#[test]
fn destructive_revelry_destroys_artifact_or_enchantment_and_burns_controller() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::SOL_RING, index::GLORIOUS_ANTHEM],
        &[destructive_revelry(), destructive_revelry()],
        &[],
    );
    let ring = lk::obj(&e, P1, index::SOL_RING);
    let anthem = lk::obj(&e, P1, index::GLORIOUS_ANTHEM);

    lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::Green, 1)]);
    lk::cast_at(&mut e, P0, destructive_revelry(), &[ring], &[]);
    assert_eq!(lk::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(lk::life(&e, P1), 18);

    lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::Green, 1)]);
    lk::cast_at(&mut e, P0, destructive_revelry(), &[anthem], &[]);
    assert_eq!(lk::zone_of(&e, anthem), Zone::Graveyard);
    assert_eq!(lk::life(&e, P1), 16);
}
