//! Black Widow, Super Spy (MSH), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "Menace. Whenever Black Widow deals combat damage to a player, that player
/// exiles cards from the top of their library until they exile a nonland card.
/// You may put a +1/+1 counter on Black Widow. If you don't, you may cast the
/// exiled nonland card until end of turn and mana of any type can be spent to
/// cast that spell."
#[test]
fn black_widow_takes_the_counter_or_the_spell() {
    for counter in [true, false] {
        let mut e = kit::table_now(
            SEED,
            &[
                (&[index::BLACK_WIDOW_SUPER_SPY], &[]),
                (&[], &[index::STORM_CROW, plains()]),
            ],
        );
        let widow = lk::obj(&e, lk::P0, index::BLACK_WIDOW_SUPER_SPY);
        assert!(keywords(&e, widow).contains(KeywordSet::MENACE));
        lk::next_main(&mut e, lk::P0);
        let crow = lk::put_on_top(&mut e, lk::P1, index::STORM_CROW);
        let land = lk::put_on_top(&mut e, lk::P1, plains());
        let below = lk::top_of(&e, lk::P1, 3)[2];
        kit::hit(&mut e, &[widow]);
        assert_eq!(kit::answer_offer(&mut e, counter), (lk::P0, vec![]));
        kit::second_main(&mut e);
        assert_eq!(lk::zone_of(&e, crow), Zone::Exile);
        assert_eq!(lk::zone_of(&e, land), Zone::Exile);
        assert_eq!(lk::zone_of(&e, below), Zone::Library);
        let grown = i16::from(counter);
        assert_eq!(pt(&e, widow), (2 + grown, 1 + grown));

        kit::only_mana(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
        assert_eq!(kit::playable(&e, lk::P0, crow), !counter, "any mana");
        assert!(!kit::playable(&e, lk::P0, land), "the nonland card alone");
        lk::next_main(&mut e, lk::P0);
        kit::only_mana(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
        assert!(!kit::playable(&e, lk::P0, crow), "until end of turn");
    }
}
