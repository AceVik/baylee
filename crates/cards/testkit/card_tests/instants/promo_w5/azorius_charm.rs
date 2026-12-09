//! `sets/2012/src/rtr/azorius_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn azorius_charm() -> CardIndex {
    card_index("e7592863-4aee-47b3-9abf-4b863ab0b6ec")
}

/// Azorius Charm (`e7592863-4aee-47b3-9abf-4b863ab0b6ec`) — {W}{U} Instant:
/// Choose one — Creatures you control gain lifelink until end of turn; or draw a card; or put
/// target attacking or blocking creature on top of its owner's library.
#[test]
fn azorius_charm_mode_0_grants_lifelink_and_mode_1_draws() {
    let mut e = lk::game(
        SEED,
        &[index::HILL_GIANT],
        &[],
        &[azorius_charm(), azorius_charm()],
        &[],
    );
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(P0)).len();

    // Mode 1: draw a card.
    lk::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Blue, 1)]);
    lk::cast_modal(&mut e, P0, azorius_charm(), 1, 0, &[], &[]);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P0)).len(),
        hand_before
    );

    // Mode 0: your creatures gain lifelink until end of turn.
    lk::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Blue, 1)]);
    lk::cast_modal(&mut e, P0, azorius_charm(), 0, 0, &[], &[]);
    assert!(
        e.state()
            .object(giant)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::LIFELINK)
    );

    lk::attack(&mut e, &[giant]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, P1), 17);
    assert_eq!(lk::life(&e, P0), 23, "lifelink gains 3 life");

    reach_their_main_phase(&mut e, P1);
    assert!(
        !e.state()
            .object(giant)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::LIFELINK),
        "lifelink expires at cleanup"
    );
}

#[test]
fn azorius_charm_mode_2_puts_attacking_creature_on_top_of_library() {
    let mut e = lk::game(SEED, &[index::GRIZZLY_BEARS], &[], &[], &[azorius_charm()]);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);

    lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[]);
    lk::pass_once(&mut e);

    lk::float(&mut e, P1, &[(ManaColor::White, 1), (ManaColor::Blue, 1)]);
    lk::cast_modal(&mut e, P1, azorius_charm(), 2, 0, &[bears], &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Library);
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(P0))
            .last()
            .copied(),
        Some(bears),
        "placed on top of owner's library"
    );
    assert_eq!(lk::life(&e, P1), 20);
}
