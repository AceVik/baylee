//! `cards/sorceries/promo_w3/life_from_the_loam.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::draw_kit as kit;
use baylee_core::generated::index;

// oracle_id = "ac8fba34-512c-4f24-999a-ab72f1ce4acb"
fn life_from_the_loam() -> CardIndex {
    card_index("ac8fba34-512c-4f24-999a-ab72f1ce4acb")
}

/// `Life from the Loam` (`{1}{G}`): returns up to three target land cards from
/// your graveyard to your hand, ignoring nonlands and opponent's graveyard lands.
#[test]
fn life_from_the_loam_returns_up_to_three_land_cards_from_your_graveyard() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest()])
        .hand(
            0,
            &[
                life_from_the_loam(),
                plains(),
                island(),
                mountain(),
                swamp(),
                index::GRIZZLY_BEARS,
            ],
        )
        .hand(1, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = in_hand(&engine, p0, plains()).unwrap();
    let p0_island = in_hand(&engine, p0, island()).unwrap();
    let p0_mountain = in_hand(&engine, p0, mountain()).unwrap();
    let p0_swamp = in_hand(&engine, p0, swamp()).unwrap();
    let p0_bears = in_hand(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let p1_plains = in_hand(&engine, p1, plains()).unwrap();

    hand_to_graveyard(&mut engine, p0, plains());
    hand_to_graveyard(&mut engine, p0, island());
    hand_to_graveyard(&mut engine, p0, mountain());
    hand_to_graveyard(&mut engine, p0, swamp());
    hand_to_graveyard(&mut engine, p0, index::GRIZZLY_BEARS);
    hand_to_graveyard(&mut engine, p1, plains());

    cast_from_hand(&mut engine, p0, life_from_the_loam());
    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected land target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 3));
    assert!(
        options.contains(&p0_plains)
            && options.contains(&p0_island)
            && options.contains(&p0_mountain)
            && options.contains(&p0_swamp)
    );
    assert!(
        !options.contains(&p0_bears),
        "nonland cards in your graveyard are excluded"
    );
    assert!(
        !options.contains(&p1_plains),
        "opponent's graveyard lands are excluded"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p0_plains, p0_island, p0_mountain],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(p0_plains).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(p0_island).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(p0_mountain).unwrap().zone, Zone::Hand);
    assert_eq!(
        engine.state().object(p0_swamp).unwrap().zone,
        Zone::Graveyard,
        "fourth untargeted land remains in graveyard"
    );
}

/// `Life from the Loam` Dredge 3 (CR 702.52a): when drawing with it in your
/// graveyard, you may mill 3 and return it to hand instead, or decline and draw.
#[test]
fn life_from_the_loam_dredge_3_mills_three_and_returns_or_declines() {
    for dredge in [true, false] {
        let mut engine = kit::duel(4310, &kit::tome_board(), &[life_from_the_loam()], &[], &[]);
        hand_to_graveyard(&mut engine, kit::P0, life_from_the_loam());
        let buried = in_graveyard(&engine, kit::P0, life_from_the_loam()).unwrap();
        let library = kit::top(&engine, kit::P0, 60);
        tap_all_mana(&mut engine, kit::P0);
        kit::tome_draw(&mut engine);

        let asked = kit::question(&engine);
        assert_eq!(
            (
                asked.player,
                asked.options,
                asked.min,
                asked.max,
                asked.prompt
            ),
            (kit::P0, vec![buried], 0, 1, ChoicePrompt::Dredge)
        );
        if dredge {
            kit::reply(&mut engine, &[buried]);
            kit::run_stack(&mut engine);
            assert_eq!(kit::hand(&engine, kit::P0), vec![buried]);
            assert_eq!(
                kit::sorted(&kit::graveyard(&engine, kit::P0)),
                kit::sorted(&library[..3]),
                "milled top 3 cards"
            );
            assert_eq!(kit::drawn_this_turn(&engine, kit::P0), 0);
        } else {
            kit::reply(&mut engine, &[]);
            kit::run_stack(&mut engine);
            assert_eq!(kit::hand(&engine, kit::P0), vec![library[0]]);
            assert_eq!(kit::graveyard(&engine, kit::P0), vec![buried]);
        }
    }
}
