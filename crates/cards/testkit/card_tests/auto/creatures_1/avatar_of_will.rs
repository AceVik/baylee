use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn avatar_of_will_costs_two_blue_with_at_least_one_empty_opponents_hand() {
    let avatar = card_index("13aa88a0-4b47-4012-ba50-002e51e637cf");
    let p0 = lk::P0;
    for (first_hand, second_hand, second_source, can_cast) in [
        (1, 1, island(), false),
        (0, 1, forest(), false),
        (0, 1, island(), true),
        (1, 0, island(), true),
    ] {
        let mut engine = Duel::table(SEED, forest(), 3)
            .battlefield(0, &[island(), second_source])
            .hand(0, &[avatar])
            .hand(1, &vec![forest(); first_hand])
            .hand(2, &vec![forest(); second_hand])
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
