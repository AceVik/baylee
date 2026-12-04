use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn rouse_offers_two_life_only_when_you_control_a_swamp_and_can_pay_two() {
    let rouse = card_index("475099d9-4743-420a-ada8-3932f5ef9e82");
    let bear = grizzly_bears();
    let p0 = lk::P0;
    for (own_land, life, eligible, pay) in [
        (forest(), 20, false, false),
        (swamp(), 1, false, false),
        (swamp(), 2, true, false),
        (swamp(), 20, true, true),
    ] {
        let mut engine = lk::game(SEED, &[own_land], &[swamp(), bear], &[rouse], &[]);
        let spell = in_hand(&engine, p0, rouse).unwrap();
        let target = lk::obj(&engine, lk::P1, bear);
        engine.dev_state_mut(p0).unwrap().players[0].life = life;
        engine.refresh_offer();
        assert_eq!(priority_offer(&engine).castable.contains(&spell), eligible);

        if pay {
            cast_with_floating(&mut engine, p0, rouse);
            if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
                let alternative = choose_cast_kind(&engine, CastModeKind::Alternative(0));
                engine
                    .apply(p0, PlayerAction::ChooseMode(alternative))
                    .unwrap();
            }
            aim_at(&mut engine, p0, target);
            assert_eq!(lk::life(&engine, p0), 18);
            assert_eq!(lk::life(&engine, lk::P1), 20);
            assert!(!is_tapped(&engine, lk::obj(&engine, p0, own_land)));
            assert!(engine.state().object(spell).unwrap().alt_cast);
            lk::settle(&mut engine);
            assert_eq!(pt(&engine, target), (4, 2));
        }
    }
}
