use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn avatar_of_fury_costs_two_red_only_when_one_opponent_controls_seven_lands() {
    let avatar = card_index("4854f836-2247-43c3-adbc-1d1ee5eaf120");
    let p0 = lk::P0;
    for (first, second, second_source, can_cast) in [
        (6, 0, mountain(), false),
        (4, 3, mountain(), false),
        (7, 0, island(), false),
        (7, 0, mountain(), true),
    ] {
        let mut engine = Duel::table(SEED, forest(), 3)
            .battlefield(0, &[mountain(), second_source])
            .battlefield(1, &vec![forest(); first])
            .battlefield(2, &vec![island(); second])
            .hand(0, &[avatar])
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
