use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

#[test]
fn massacre_casts_free_only_with_your_swamp_and_an_opponents_plains() {
    let massacre = card_index("ce1866e9-28de-4bcc-9999-11958e6c13a6");
    let bear = index::GRIZZLY_BEARS;
    let (p0, p1) = (lk::P0, lk::P1);
    for (own_land, opposing_land, free_cast) in [
        (swamp(), plains(), true),
        (forest(), plains(), false),
        (swamp(), mountain(), false),
        (plains(), swamp(), false),
    ] {
        let mut engine = lk::game(
            SEED,
            &[own_land, bear],
            &[opposing_land, bear],
            &[massacre],
            &[],
        );
        let spell = in_hand(&engine, p0, massacre).unwrap();
        assert_eq!(priority_offer(&engine).castable.contains(&spell), free_cast);
        if free_cast {
            cast_with_floating(&mut engine, p0, massacre);
            if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
                let mode = choose_cast_kind(&engine, CastModeKind::Alternative(0));
                engine.apply(p0, PlayerAction::ChooseMode(mode)).unwrap();
            }
            assert!(engine.state().object(spell).unwrap().alt_cast);
            lk::settle(&mut engine);
            assert!(in_graveyard(&engine, p0, bear).is_some());
            assert!(in_graveyard(&engine, p1, bear).is_some());
            assert!(!is_tapped(&engine, lk::obj(&engine, p0, own_land)));
        }
    }
}
