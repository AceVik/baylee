//! Behavioral tests for Impelled Giant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn impelled_giant() -> CardIndex {
    card_index("eb7c9442-7bfa-4bcf-a394-b5de187f224a")
}

#[test]
fn impelled_giant_taps_other_red_creature_for_tapped_power_pump() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[impelled_giant(), earth_elemental(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, impelled_giant()).expect("giant on board");
    let elemental = on_battlefield(&engine, p0, earth_elemental()).expect("red elemental");
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("green elf");
    assert_eq!(pt(&engine, giant), (3, 3));
    assert!(keywords(&engine, giant).contains(KeywordSet::TRAMPLE));

    activate(&mut engine, p0, impelled_giant(), 0);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected red creature choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&elemental));
    assert!(!options.contains(&giant), "must be another red creature");
    assert!(!options.contains(&elf), "green elf is not red");

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elemental],
            },
        )
        .unwrap();
    assert!(is_tapped(&engine, elemental));
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, giant), (7, 3));

    // +4/+0 expires at end of turn.
    pass_until(&mut engine, |e| e.state().turn.number >= 2);
    assert_eq!(pt(&engine, giant), (3, 3));
}
