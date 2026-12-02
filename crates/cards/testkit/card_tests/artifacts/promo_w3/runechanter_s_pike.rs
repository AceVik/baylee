#[allow(clippy::wildcard_imports)]
use super::*;

fn runechanter_s_pike() -> CardIndex {
    card_index("2efea460-c3e1-4578-a587-134e13bdf264")
}

fn volcanic_spray() -> CardIndex {
    card_index("dcf3cd72-3c3d-4847-83be-105966b0cd6a")
}

#[test]
fn runechanters_pike_grants_first_strike_and_power_per_own_graveyard_spell() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[runechanter_s_pike(), llanowar_elves(), forest(), forest()],
        )
        .hand(0, &[lightning_bolt(), volcanic_spray(), plains()])
        .battlefield(1, &[hill_giant()])
        .hand(1, &[disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _ = hand_to_graveyard(&mut engine, p0, lightning_bolt());
    let _ = hand_to_graveyard(&mut engine, p0, volcanic_spray());
    let _ = hand_to_graveyard(&mut engine, p0, plains());
    let _ = hand_to_graveyard(&mut engine, p1, disenchant());

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let giant = on_battlefield(&engine, p1, hill_giant()).unwrap();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, runechanter_s_pike(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    // 1 instant + 1 sorcery in P0's graveyard (ignores P0 land & P1 instant) -> +2/+0 -> 3/1 First Strike.
    assert_eq!(pt(&engine, elves), (3, 1));
    assert!(keywords(&engine, elves).contains(KeywordSet::FIRST_STRIKE));

    // Kills 3/3 Hill Giant in First Strike damage before Giant deals combat damage back.
    let _ = attack_and_collect_blocks(&mut engine, elves, p1);
    legends_kit::block(&mut engine, &[(giant, elves)]);
    legends_kit::through_combat(&mut engine);

    assert!(in_graveyard(&engine, p1, hill_giant()).is_some());
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
}
