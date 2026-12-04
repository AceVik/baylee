use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn avatar_of_hope_costs_two_white_at_three_life() {
    let avatar = card_index("e2f22cef-9494-4356-aa5c-619aecd7e74d");
    let p0 = lk::P0;
    for (your_life, their_life, second_source, can_cast) in [
        (4, 3, plains(), false),
        (3, 20, island(), false),
        (3, 20, plains(), true),
        (2, 20, plains(), true),
    ] {
        let mut engine = Duel::new(SEED, forest())
            .battlefield(0, &[plains(), second_source])
            .hand(0, &[avatar])
            .life(0, your_life)
            .life(1, their_life)
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, p0);
        let card = in_hand(&engine, p0, avatar).unwrap();
        tap_all_mana(&mut engine, p0);
        assert_eq!(priority_offer(&engine).castable.contains(&card), can_cast);
        if can_cast {
            cast_with_floating(&mut engine, p0, avatar);
            lk::settle(&mut engine);
            assert_eq!(on_battlefield(&engine, p0, avatar), Some(card));
            assert_eq!(lk::pool_total(&engine, p0), 0);
        }
    }
}
