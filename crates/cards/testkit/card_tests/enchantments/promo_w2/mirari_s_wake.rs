//! `cards/2002/src/jud/mirari_s_wake.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mirari_s_wake() -> CardIndex {
    card_index("852657c0-18a4-4b28-b9ae-7728acdb5044")
}

/// `Mirari's Wake` ({3}{G}{W}, Enchantment):
/// Buffs only your creatures by +1/+1 and adds 1 extra mana of a type produced
/// whenever you tap a land for mana (leaving opponents and nonlands untouched).
#[test]
fn mirari_s_wake_pumps_your_creatures_and_doubles_your_land_mana_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[mirari_s_wake(), grizzly_bears(), forest(), llanowar_elves()],
        )
        .battlefield(1, &[grizzly_bears(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let their_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    assert_eq!(pt(&engine, my_bears), (3, 3));
    assert_eq!(pt(&engine, their_bears), (2, 2));

    // P0 taps Forest -> gets {G}{G}; Llanowar Elves -> only {G} (total 3).
    let my_forest = on_battlefield(&engine, p0, forest()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: my_forest })
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        2
    );
    activate(&mut engine, p0, llanowar_elves(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        3
    );

    // P1 tapping P1's Forest gets only 1 {G}.
    reach_their_main_phase(&mut engine, p1);
    let their_forest = on_battlefield(&engine, p1, forest()).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ActivateManaAbility {
                source: their_forest,
            },
        )
        .unwrap();
    assert_eq!(
        engine.state().players[1]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
}
