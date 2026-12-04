use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn mogg_salvage_casts_free_only_with_your_mountain_and_an_opponents_island() {
    let salvage = card_index("0923ad85-2ea4-4463-8f71-b7d0a162b486");
    let artifact = card_index("c97361b5-af16-4a7b-af85-a429dbaf4ad2");
    let (p0, p1) = (lk::P0, lk::P1);
    for (own_land, opposing_land, free_cast) in [
        (mountain(), island(), true),
        (forest(), island(), false),
        (mountain(), plains(), false),
        (island(), mountain(), false),
    ] {
        let mut engine = lk::game(
            SEED,
            &[own_land],
            &[opposing_land, artifact],
            &[salvage],
            &[],
        );
        let spell = in_hand(&engine, p0, salvage).unwrap();
        assert_eq!(priority_offer(&engine).castable.contains(&spell), free_cast);
        if free_cast {
            let target = lk::obj(&engine, p1, artifact);
            cast_with_floating(&mut engine, p0, salvage);
            if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
                let mode = choose_cast_kind(&engine, CastModeKind::Alternative(0));
                engine.apply(p0, PlayerAction::ChooseMode(mode)).unwrap();
            }
            aim_at(&mut engine, p0, target);
            assert!(engine.state().object(spell).unwrap().alt_cast);
            lk::settle(&mut engine);
            assert_eq!(in_graveyard(&engine, p1, artifact), Some(target));
            assert!(!is_tapped(&engine, lk::obj(&engine, p0, own_land)));
        }
    }
}
