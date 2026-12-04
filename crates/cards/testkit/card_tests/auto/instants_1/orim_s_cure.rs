use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn orims_cure_taps_an_untapped_creature_you_control_if_you_control_a_plains() {
    let cure = card_index("61eacaab-625b-499c-8602-f37ad5dda138");
    let bear = grizzly_bears();
    let artifact = card_index("c97361b5-af16-4a7b-af85-a429dbaf4ad2");
    let p0 = lk::P0;
    for (land, setup_card, can_cast) in [
        (plains(), bear, true),
        (forest(), bear, false),
        (plains(), artifact, false),
    ] {
        let mut engine = lk::game(
            SEED,
            &[land, llanowar_elves()],
            &[bear],
            &[setup_card, cure],
            &[],
        );
        let spell = in_hand(&engine, p0, cure).unwrap();
        let target = lk::obj(&engine, lk::P1, bear);
        let elf = lk::obj(&engine, p0, llanowar_elves());

        tap_all_mana(&mut engine, p0);
        cast_with_floating(&mut engine, p0, setup_card);
        lk::settle(&mut engine);
        assert!(is_tapped(&engine, elf));
        assert_eq!(lk::pool_total(&engine, p0), 0);
        assert_eq!(priority_offer(&engine).castable.contains(&spell), can_cast);

        if can_cast {
            let newly_summoned = lk::obj(&engine, p0, bear);
            assert!(!is_tapped(&engine, newly_summoned));
            cast_with_floating(&mut engine, p0, cure);
            if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
                let alternative = choose_cast_kind(&engine, CastModeKind::Alternative(0));
                engine
                    .apply(p0, PlayerAction::ChooseMode(alternative))
                    .unwrap();
            }
            aim_at(&mut engine, p0, target);
            let Pending::ChooseCards {
                player,
                options,
                prompt: ChoicePrompt::CostTap,
                ..
            } = engine.pending()
            else {
                panic!("expected a creature to tap");
            };
            assert_eq!((*player, options.as_slice()), (p0, &[newly_summoned][..]));
            engine
                .apply(
                    p0,
                    PlayerAction::ChooseObjects {
                        objects: vec![newly_summoned],
                    },
                )
                .unwrap();
            assert!(is_tapped(&engine, newly_summoned));
            assert!(engine.state().object(spell).unwrap().alt_cast);
            assert_eq!(engine.state().object(spell).unwrap().zone, Zone::Stack);
            assert_eq!(lk::pool_total(&engine, p0), 0);
            lk::settle(&mut engine);
        }
    }
}
