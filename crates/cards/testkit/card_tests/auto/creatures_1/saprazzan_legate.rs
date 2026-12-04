use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn saprazzan_legate_casts_free_only_with_your_island_and_an_opponents_mountain() {
    let legate = card_index("d20b62fc-e248-4c84-87ac-7319b92531d4");
    for (own_land, opposing_land, free_cast) in [
        (island(), mountain(), true),
        (plains(), mountain(), false),
        (island(), forest(), false),
        (mountain(), island(), false),
    ] {
        let p0 = lk::P0;
        let mut engine = lk::game(SEED, &[own_land], &[opposing_land], &[legate], &[]);
        let card = in_hand(&engine, p0, legate).unwrap();

        assert_eq!(priority_offer(&engine).castable.contains(&card), free_cast);
        if free_cast {
            cast_with_floating(&mut engine, p0, legate);
            if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
                let mode = choose_cast_kind(&engine, CastModeKind::Alternative(0));
                engine.apply(p0, PlayerAction::ChooseMode(mode)).unwrap();
            }
            assert!(engine.state().object(card).unwrap().alt_cast);
            lk::settle(&mut engine);
            assert_eq!(on_battlefield(&engine, p0, legate), Some(card));
            assert!(!is_tapped(&engine, lk::obj(&engine, p0, own_land)));
        }
    }
}
