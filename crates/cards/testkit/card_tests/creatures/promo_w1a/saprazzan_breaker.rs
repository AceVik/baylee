//! `cards/creatures/promo_w1a/saprazzan_breaker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn saprazzan_breaker() -> CardIndex {
    card_index("f3413f57-229e-49dd-a776-6905b80b2b12")
}

/// Saprazzan Breaker ({4}{U} 3/3 Beast):
/// "{U}: Mill a card. If a land card was milled this way, this creature can't
/// be blocked this turn."
#[test]
fn saprazzan_breaker_becomes_unblocked_this_turn_only_when_a_land_is_milled() {
    // Nonland on top: milling Grizzly Bears does NOT grant unblockable.
    let mut e_miss = lk::game(
        SEED,
        &[saprazzan_breaker()],
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[],
    );
    let breaker = lk::obj(&e_miss, lk::P0, saprazzan_breaker());
    let blocker = lk::obj(&e_miss, lk::P1, grizzly_bears());
    let nonland = in_hand(&e_miss, lk::P0, grizzly_bears()).unwrap();
    e_miss
        .dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            nonland,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    lk::float(&mut e_miss, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::use_ability(&mut e_miss, lk::P0, saprazzan_breaker(), 0, &[], &[]);
    assert!(in_graveyard(&e_miss, lk::P0, grizzly_bears()).is_some());
    let offer = lk::attack(&mut e_miss, &[breaker]);
    assert!(
        lk::may_block(&offer, blocker, breaker),
        "milling a nonland leaves Saprazzan Breaker blockable"
    );

    // Land on top (filler Forest): milling it makes Breaker unblockable this turn only.
    let mut e_hit = lk::game(SEED, &[saprazzan_breaker()], &[grizzly_bears()], &[], &[]);
    let breaker = lk::obj(&e_hit, lk::P0, saprazzan_breaker());
    let blocker = lk::obj(&e_hit, lk::P1, grizzly_bears());
    lk::float(&mut e_hit, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::use_ability(&mut e_hit, lk::P0, saprazzan_breaker(), 0, &[], &[]);
    assert!(in_graveyard(&e_hit, lk::P0, forest()).is_some());

    let offer = lk::attack(&mut e_hit, &[breaker]);
    assert!(
        !lk::may_block(&offer, blocker, breaker),
        "milling a land makes Saprazzan Breaker unblockable this turn"
    );
    lk::block(&mut e_hit, &[]);
    lk::through_combat(&mut e_hit);
    assert_eq!(lk::life(&e_hit, lk::P1), 17);

    // Next turn, without activating again, Breaker can be blocked normally.
    reach_their_main_phase(&mut e_hit, lk::P1);
    reach_their_main_phase(&mut e_hit, lk::P0);
    let next_offer = lk::attack(&mut e_hit, &[breaker]);
    assert!(lk::may_block(&next_offer, blocker, breaker));
}
