//! `halo_forager.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// One mana paid as X finds the spell with mana value 1 in any graveyard, and
/// it is exiled afterwards.
#[test]
fn x_is_the_mana_value_of_the_spell_it_finds() {
    let forager = card_index("210d1077-6e60-4f06-a8a4-10b842979ac5");
    let (bolt, other) = (index::LIGHTNING_BOLT, index::DIVINATION);
    let mut e = lk::game_now(SEED, &[], &[], &[forager, other], &[bolt]);
    let (found, missed) = (
        lk::into_graveyard(&mut e, P1, bolt),
        lk::into_graveyard(&mut e, P0, other),
    );
    let before = lk::life(&e, P0) + lk::life(&e, P1);
    lk::float(
        &mut e,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    let card = in_hand(&e, P0, forager).unwrap();
    lk::cast_card(&mut e, P0, card, &[], &[], &[]);
    lk::resolve_with(&mut e, &[found, missed]);
    assert_eq!(lk::life(&e, P0) + lk::life(&e, P1), before - 3);
    assert_eq!(lk::zone_of(&e, found), Zone::Exile);
    assert_eq!(lk::zone_of(&e, missed), Zone::Graveyard);
}
