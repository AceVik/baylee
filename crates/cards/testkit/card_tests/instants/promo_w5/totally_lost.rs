//! `sets/2013/src/gtc/totally_lost.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn totally_lost() -> CardIndex {
    card_index("e0462a2c-fb88-495f-813b-6476ee3e62bb")
}

/// Totally Lost (`e0462a2c-fb88-495f-813b-6476ee3e62bb`) — {4}{U} Instant:
/// "Put target nonland permanent on top of its owner's library."
#[test]
fn totally_lost_puts_nonland_permanent_on_top_of_owners_library_and_excludes_lands() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::SOL_RING, forest()],
        &[totally_lost()],
        &[],
    );
    let ring = lk::obj(&e, P1, index::SOL_RING);
    let land = lk::obj(&e, P1, forest());

    lk::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut e, P0, totally_lost());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(options.contains(&ring));
    assert!(!options.contains(&land), "lands cannot be targeted");

    lk::aim(&mut e, &[ring], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, ring), Zone::Library);
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(P1))
            .last()
            .copied(),
        Some(ring),
        "placed on top of owner's library"
    );
}
