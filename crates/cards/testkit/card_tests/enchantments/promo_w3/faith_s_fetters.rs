//! `cards/2005/src/rav/faith_s_fetters.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn faith_s_fetters() -> CardIndex {
    card_index("2b2d76f5-4c9b-49dc-b202-68095e2d9b29")
}

fn goblin_cannon() -> CardIndex {
    card_index("c939e74d-4206-4ad1-bdaa-84103db0ac41")
}

/// `Faith's Fetters` ({3}{W}, Enchantment — Aura):
/// Entering gains 4 life; enchanted permanent cannot attack, block, or activate
/// non-mana abilities while its mana abilities remain legal.
#[test]
fn faith_s_fetters_gains_four_locks_combat_and_nonmana_abilities_but_allows_mana() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(
            1,
            &[goblin_cannon(), llanowar_elves(), mountain(), mountain()],
        )
        .hand(0, &[faith_s_fetters(), faith_s_fetters()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let cannon = on_battlefield(&engine, p1, goblin_cannon()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let plains_ids = all_on_battlefield(&engine, p0, plains());

    // First Fetters enchants Goblin Cannon -> +4 life (24) and locks Cannon's {2} ping ability.
    tap_mana_where(&mut engine, p0, |id| plains_ids[..4].contains(&id));
    cast_with_floating(&mut engine, p0, faith_s_fetters());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![cannon],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 24);

    // Second Fetters enchants Llanowar Elves -> +4 life (28), cannot attack/block, mana ability allowed!
    tap_mana_where(&mut engine, p0, |id| plains_ids[4..8].contains(&id));
    cast_with_floating(&mut engine, p0, faith_s_fetters());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 28);
    assert!(keywords(&engine, elves).contains(KeywordSet::CANT_ATTACK));
    assert!(keywords(&engine, elves).contains(KeywordSet::CANT_BLOCK));

    reach_their_main_phase(&mut engine, p1);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(
        !legal.abilities.iter().any(|&(src, _)| src == cannon),
        "non-mana activated ability on Goblin Cannon is locked"
    );
    assert!(
        legal.abilities.contains(&(elves, 0)),
        "mana ability on enchanted Llanowar Elves stays usable"
    );
}
