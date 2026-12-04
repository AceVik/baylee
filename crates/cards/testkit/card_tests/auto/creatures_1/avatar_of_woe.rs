use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn avatar_of_woe_counts_ten_creature_cards_across_both_graveyards() {
    let avatar = card_index("2da5aa33-3794-4f83-936c-9d8640833d86");
    let bear = grizzly_bears();
    let (p0, p1) = (lk::P0, lk::P1);
    for (other_count, second_source, can_cast) in [
        (4, swamp(), false),
        (5, island(), false),
        (5, swamp(), true),
    ] {
        let mut your_hand = vec![bear; 5];
        your_hand.push(avatar);
        let mut their_hand = vec![bear; other_count];
        their_hand.extend([forest(), forest()]);
        let mut engine = lk::game(
            SEED,
            &[swamp(), second_source],
            &[],
            &your_hand,
            &their_hand,
        );
        for _ in 0..5 {
            hand_to_graveyard(&mut engine, p0, bear);
        }
        for _ in 0..other_count {
            hand_to_graveyard(&mut engine, p1, bear);
        }
        hand_to_graveyard(&mut engine, p1, forest());
        hand_to_graveyard(&mut engine, p1, forest());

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
