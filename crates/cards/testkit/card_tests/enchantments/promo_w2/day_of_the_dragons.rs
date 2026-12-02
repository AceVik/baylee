//! `cards/2003/src/scg/day_of_the_dragons.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn day_of_the_dragons() -> CardIndex {
    card_index("c4df259a-cdd4-420a-8e3d-7b69da5c9f6f")
}

/// `Day of the Dragons` ({4}{U}{U}{U}, Enchantment):
/// ETB exiles all creatures you control and creates that many 5/5 red Dragon
/// tokens with flying; leaving the battlefield sacrifices all your Dragons and
/// returns the exiled creatures under your control.
#[test]
fn day_of_the_dragons_swaps_your_creatures_for_dragons_and_restores_on_ltb() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                forest(),
                forest(),
                grizzly_bears(),
                llanowar_elves(),
            ],
        )
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[day_of_the_dragons(), naturalize()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    cast_with_floating(&mut engine, p0, day_of_the_dragons());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_none());
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_none());
    assert!(
        on_battlefield(&engine, p1, gray_ogre()).is_some(),
        "opponents' creatures unaffected"
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p0)).len(), 2);

    let dragons = tokens_of(&engine, p0);
    assert_eq!(dragons.len(), 2);
    for dragon in dragons {
        assert_eq!(pt(&engine, dragon), (5, 5));
        assert!(keywords(&engine, dragon).contains(KeywordSet::FLYING));
    }

    // Destroy Day of the Dragons -> Dragons are sacrificed and Bears + Elves return.
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    cast_with_floating(&mut engine, p0, naturalize());
    let day = on_battlefield(&engine, p0, day_of_the_dragons()).unwrap();
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![day] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(tokens_of(&engine, p0).is_empty());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .is_empty()
    );
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
}
