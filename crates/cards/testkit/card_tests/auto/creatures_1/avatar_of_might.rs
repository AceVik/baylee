use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn avatar_of_might_counts_four_more_creatures_for_one_opponent() {
    let avatar = card_index("68d84ffa-5bd0-4ed9-a987-6cef13095438");
    let bear = grizzly_bears();
    let p0 = lk::P0;
    for (first, second, second_source, can_cast) in [
        (5, 0, forest(), false),
        (4, 4, forest(), false),
        (6, 0, island(), false),
        (6, 0, forest(), true),
    ] {
        let mut engine = Duel::table(SEED, forest(), 3)
            .battlefield(0, &[forest(), second_source, bear, bear])
            .battlefield(1, &vec![bear; first])
            .battlefield(2, &vec![bear; second])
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
