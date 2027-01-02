//! `temporary_lockdown.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Exile each nonland permanent with mana value 2 or less until this
/// enchantment leaves the battlefield": a token does not come back.
#[test]
fn small_things_wait_for_its_end() {
    let lockdown = card_index("b21c99b3-b975-4428-9c9a-326ded2fa8dc");
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = lk::game_now(
        SEED,
        &[index::FOREST, bears],
        &[index::MIND_STONE, giant],
        &[index::RAISE_THE_ALARM, lockdown],
        &[index::DISENCHANT],
    );
    let ids = [
        lk::obj(&e, P0, index::FOREST),
        lk::obj(&e, P0, bears),
        lk::obj(&e, P1, index::MIND_STONE),
        lk::obj(&e, P1, giant),
    ];
    lk::float(&mut e, P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, P0, index::RAISE_THE_ALARM);
    lk::settle(&mut e);
    assert_eq!(lk::token_names(&e, P0).len(), 2);
    cast_with_floating(&mut e, P0, lockdown);
    lk::settle(&mut e);
    assert_eq!(
        ids.map(|id| lk::zone_of(&e, id)),
        [
            Zone::Battlefield,
            Zone::Exile,
            Zone::Exile,
            Zone::Battlefield
        ]
    );
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::White, 2)]);
    let id = lk::obj(&e, P0, lockdown);
    lk::cast_at(&mut e, P1, index::DISENCHANT, &[id], &[]);
    assert_eq!(ids.map(|id| lk::zone_of(&e, id)), [Zone::Battlefield; 4]);
    assert_eq!(lk::token_names(&e, P0).len(), 0);
}
