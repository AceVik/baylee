//! `sets/2013/src/gtc/boros_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn boros_charm() -> CardIndex {
    card_index("2679d0dd-ba30-4a1c-b6a0-b3ac6c790496")
}

/// Boros Charm (`2679d0dd-ba30-4a1c-b6a0-b3ac6c790496`) — {R}{W} Instant:
/// Choose one — Deal 4 damage to target player or planeswalker; or permanents you control gain
/// indestructible until end of turn; or target creature gains double strike until end of turn.
#[test]
fn boros_charm_mode_0_burns_player_and_mode_1_grants_indestructible() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SOL_RING],
        &[],
        &[boros_charm(), boros_charm(), index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let ring = lk::obj(&e, P0, index::SOL_RING);

    // Mode 0: 4 damage to target player.
    lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::White, 1)]);
    lk::cast_modal(&mut e, P0, boros_charm(), 0, 0, &[], &[P1]);
    assert_eq!(lk::life(&e, P1), 16);

    // Mode 1: all permanents you control gain indestructible until end of turn.
    lk::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::White, 1)]);
    lk::cast_modal(&mut e, P0, boros_charm(), 1, 0, &[], &[]);
    assert!(
        e.state()
            .object(ring)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::INDESTRUCTIBLE)
    );
    lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Battlefield,
        "indestructible survives lethal damage"
    );
}

#[test]
fn boros_charm_mode_2_grants_double_strike_until_end_of_turn() {
    let mut e = lk::game(SEED, &[index::HILL_GIANT], &[], &[boros_charm()], &[]);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);

    lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::White, 1)]);
    lk::cast_modal(&mut e, P0, boros_charm(), 2, 0, &[giant], &[]);

    lk::attack(&mut e, &[giant]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, P1),
        14,
        "3/3 with double strike deals 6 combat damage"
    );
}
