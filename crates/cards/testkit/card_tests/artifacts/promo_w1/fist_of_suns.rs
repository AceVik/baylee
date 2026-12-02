#[allow(clippy::wildcard_imports)]
use super::*;

fn fist_of_suns() -> CardIndex {
    card_index("6fd5e591-fae8-4128-a4d3-a848c8a8ffda")
}

fn lunar_avenger() -> CardIndex {
    card_index("ab42fb8b-c463-45db-b71d-ed847c9abf1f")
}

#[test]
fn fist_of_suns_lets_only_controller_cast_seven_drop_for_wubrg() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                fist_of_suns(),
                plains(),
                island(),
                swamp(),
                mountain(),
                forest(),
            ],
        )
        .hand(0, &[lunar_avenger()])
        .battlefield(1, &[plains(), island(), swamp(), mountain(), forest()])
        .hand(1, &[lunar_avenger()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let fist_id = on_battlefield(&engine, p0, fist_of_suns()).unwrap();
    let avenger_p0 = in_hand(&engine, p0, lunar_avenger()).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(
        priority_offer(&engine).castable.contains(&avenger_p0),
        "WUBRG pays for a 7-mana spell while Fist of Suns is out"
    );
    engine
        .apply(p0, PlayerAction::CastSpell { card: avenger_p0 })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let idx = choose_cast_kind(&engine, CastModeKind::Permission(Some(fist_id)));
        engine.apply(p0, PlayerAction::ChooseMode(idx)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    let bf_avenger = on_battlefield(&engine, p0, lunar_avenger()).unwrap();
    assert_eq!(
        counters_on(&engine, bf_avenger, CounterKind::P1P1),
        5,
        "spent W+U+B+R+G triggers 5-color Sunburst"
    );

    // Opponent with WUBRG cannot use P0's Fist of Suns to cast a 7-drop.
    reach_their_main_phase(&mut engine, p1);
    let avenger_p1 = in_hand(&engine, p1, lunar_avenger()).unwrap();
    tap_all_mana(&mut engine, p1);
    assert!(
        !priority_offer(&engine).castable.contains(&avenger_p1),
        "Fist of Suns applies only to spells you cast"
    );
}

#[test]
fn fist_of_suns_offers_alt_cost_alongside_normal_cost_and_spends_five() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                fist_of_suns(),
                plains(),
                island(),
                swamp(),
                mountain(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[lunar_avenger()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let fist_id = on_battlefield(&engine, p0, fist_of_suns()).unwrap();
    let avenger = in_hand(&engine, p0, lunar_avenger()).unwrap();
    tap_all_mana(&mut engine, p0);
    engine
        .apply(p0, PlayerAction::CastSpell { card: avenger })
        .unwrap();

    assert!(matches!(engine.pending(), Pending::ChooseCastMode { .. }));
    let alt = choose_cast_kind(&engine, CastModeKind::Permission(Some(fist_id)));
    engine.apply(p0, PlayerAction::ChooseMode(alt)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        legends_kit::pool_total(&engine, p0),
        2,
        "paying {{W}}{{U}}{{B}}{{R}}{{G}} out of 7 mana leaves 2 green unspent"
    );
    assert!(on_battlefield(&engine, p0, lunar_avenger()).is_some());
}
