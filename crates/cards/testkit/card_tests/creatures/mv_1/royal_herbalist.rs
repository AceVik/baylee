//! `cards/creatures/mv_1/royal_herbalist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::partials_w2c_kit::life;

fn royal_herbalist() -> CardIndex {
    card_index("b3baf498-3be7-4a22-8fed-806d8d8ac748")
}

/// Royal Herbalist requires two mana in addition to the top card of the library.
#[test]
fn royal_herbalist_offers_no_life_gain_without_its_cost() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[royal_herbalist(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let herbalist = on_battlefield(&engine, p0, royal_herbalist()).unwrap();
    let life_before = life(&engine, p0);
    let library_before = engine.state().zones.list(ZoneLocation::Library(p0)).len();
    tap_all_mana(&mut engine, p0);

    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("priority, got {:?}", engine.pending())
    };
    assert!(
        !legal
            .abilities
            .iter()
            .any(|(source, _)| *source == herbalist),
        "one Plains cannot pay the mana cost"
    );
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::ActivateAbility {
                    source: herbalist,
                    ability_index: 0,
                },
            )
            .is_err(),
        "and nothing can be activated"
    );
    assert_eq!(life(&engine, p0), life_before);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).len(),
        library_before
    );
}
