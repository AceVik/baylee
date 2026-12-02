//! `crates/cards/sets/2008/src/mor/inspired_sprite.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn inspired_sprite() -> CardIndex {
    card_index("c3700173-d23a-4b73-b710-72aae82f0dfd")
}

fn stonybrook_banneret() -> CardIndex {
    card_index("0d6202c7-b19c-429a-85c4-332024381dd7")
}

#[test]
fn inspired_sprite_loots_and_untaps_when_casting_wizard() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, island())
            .battlefield(0, &[inspired_sprite()])
            .hand(0, &[stonybrook_banneret(), mountain()]),
    );
    let sprite = on_battlefield(&e, p0, inspired_sprite()).expect("Sprite");
    let mtn = in_hand(&e, p0, mountain()).expect("Mountain");
    assert!(keywords(&e, sprite).contains(KeywordSet::FLASH));
    assert!(keywords(&e, sprite).contains(KeywordSet::FLYING));

    activate(&mut e, p0, inspired_sprite(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![mtn]);
    pass_until(&mut e, stack_is_empty);
    assert!(is_tapped(&e, sprite));

    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, stonybrook_banneret());
    pass_until(&mut e, stack_is_empty);
    assert!(!is_tapped(&e, sprite));
}
