//! `cards/2000/src/inv/overabundance.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn overabundance() -> CardIndex {
    card_index("b1ee0503-be92-4a06-89cd-5dfa937930d3")
}

/// `Overabundance` ({1}{R}{G}, Enchantment):
/// Tapping any land for mana (either player's) produces one extra mana of a
/// type that land produced and deals 1 damage to that player, while nonland
/// mana abilities (`Llanowar Elves`, `Sol Ring`) neither double nor ping.
#[test]
fn overabundance_doubles_land_mana_and_pings_tapper_but_ignores_nonlands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[overabundance(), forest(), llanowar_elves(), sol_ring()],
        )
        .battlefield(1, &[mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_forest = on_battlefield(&engine, p0, forest()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: p0_forest })
        .unwrap();
    assert!(stack_is_empty(&engine));
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        2
    );
    assert_eq!(life_of(&engine, p0), 19);

    // Nonland mana creature adds only 1 green mana and deals 0 damage.
    activate(&mut engine, p0, llanowar_elves(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        3
    );
    assert_eq!(life_of(&engine, p0), 19);

    // Nonland mana artifact Sol Ring adds only {C}{C} and deals 0 damage.
    let ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    if legal.mana_abilities.contains(&ring) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: ring })
            .unwrap();
    } else {
        activate(&mut engine, p0, sol_ring(), 0);
    }
    assert_eq!(engine.state().players[0].mana_pool.total(), 5);
    assert_eq!(life_of(&engine, p0), 19);

    // Opponent tapping a Mountain also gets 2 red mana and takes 1 damage.
    reach_their_main_phase(&mut engine, p1);
    let p1_mountain = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ActivateManaAbility {
                source: p1_mountain,
            },
        )
        .unwrap();
    assert!(stack_is_empty(&engine));
    assert_eq!(
        engine.state().players[1]
            .mana_pool
            .available(ManaColor::Red),
        2
    );
    assert_eq!(life_of(&engine, p1), 19);
}
