#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn cleansing_meditation_threshold_returns_all_destroyed_cards_you_own_under_your_control() {
    let mut e = prepared(
        &[index::CLEANSING_MEDITATION],
        &[index::ZOMBIE_INFESTATION],
        &[index::FROZEN_AETHER],
    );
    let my_ench = on_battlefield(&e, P0, index::ZOMBIE_INFESTATION).unwrap();
    let shared_ench = on_battlefield(&e, P1, index::FROZEN_AETHER).unwrap();
    // P0 owns Frozen Aether, P1 currently controls it.
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(shared_ench)
        .unwrap()
        .owner = P0;
    seed_graveyard(&mut e, P0, 7);
    cast_from_hand(&mut e, P0, index::CLEANSING_MEDITATION);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, my_ench), Zone::Battlefield);
    assert_eq!(kit1::controller_of(&e, my_ench), P0);
    assert_eq!(kit2::zone_of(&e, shared_ench), Zone::Battlefield);
    assert_eq!(
        kit1::controller_of(&e, shared_ench),
        P0,
        "opponent-controlled enchantment owned by you returns under your control"
    );
}

#[test]
fn cleansing_meditation_without_threshold_does_not_return_enchantments() {
    let mut e = prepared(&[index::CLEANSING_MEDITATION], &[index::FROZEN_AETHER], &[]);
    let ench = on_battlefield(&e, P0, index::FROZEN_AETHER).unwrap();
    cast_from_hand(&mut e, P0, index::CLEANSING_MEDITATION);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, ench), Zone::Graveyard);
}
