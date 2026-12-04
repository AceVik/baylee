use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn refreshing_rain_casts_free_only_with_your_forest_and_an_opponents_swamp() {
    let rain = card_index("c6f69168-71c2-41a2-ab95-cfd7baf0ba68");
    let (p0, p1) = (lk::P0, lk::P1);
    for (own_land, opposing_land, free_cast) in [
        (forest(), swamp(), true),
        (plains(), swamp(), false),
        (forest(), mountain(), false),
        (swamp(), forest(), false),
    ] {
        let mut engine = lk::game(SEED, &[own_land], &[opposing_land], &[rain], &[]);
        let spell = in_hand(&engine, p0, rain).unwrap();
        assert_eq!(priority_offer(&engine).castable.contains(&spell), free_cast);
        if free_cast {
            cast_with_floating(&mut engine, p0, rain);
            if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
                let mode = choose_cast_kind(&engine, CastModeKind::Alternative(0));
                engine.apply(p0, PlayerAction::ChooseMode(mode)).unwrap();
            }
            let Pending::ChoosePlayer { player, options } = engine.pending() else {
                panic!("expected a target player, got {:?}", engine.pending());
            };
            assert_eq!(*player, p0);
            assert!(options.contains(&p1));
            engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
            assert!(engine.state().object(spell).unwrap().alt_cast);
            lk::settle(&mut engine);
            assert_eq!(lk::life(&engine, p1), 26);
            assert_eq!(lk::life(&engine, p0), 20);
            assert!(!is_tapped(&engine, lk::obj(&engine, p0, own_land)));
        }
    }
}
