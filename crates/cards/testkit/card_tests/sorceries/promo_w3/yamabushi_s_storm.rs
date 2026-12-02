//! `cards/sorceries/promo_w3/yamabushi_s_storm.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "3dfeb0c5-85d6-48fb-b924-d7b77f4b89d6"
fn yamabushi_s_storm() -> CardIndex {
    card_index("3dfeb0c5-85d6-48fb-b924-d7b77f4b89d6")
}

/// `Yamabushi's Storm` (`{1}{R}`): deals 1 damage to each creature and exiles
/// any creature dealt damage this way if it would die this turn (both directly
/// and from later damage this turn), while creatures not damaged by it still
/// die to the graveyard normally.
#[test]
fn yamabushi_s_storm_exiles_creatures_damaged_by_it_that_die_this_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .battlefield(1, &[index::LLANOWAR_ELVES, index::GRIZZLY_BEARS])
        .hand(
            0,
            &[
                yamabushi_s_storm(),
                index::ORNITHOPTER,
                index::SHOCK,
                index::SHOCK,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mtns = all_on_battlefield(&engine, p0, mountain());
    let p1_elf = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();
    let p1_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    // 1. Cast Yamabushi's Storm: kills 1/1 Elf (exiled!) and marks 1 on 2/2 Bears.
    tap_mana_where(&mut engine, p0, |id| mtns[..2].contains(&id));
    cast_with_floating(&mut engine, p0, yamabushi_s_storm());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(p1_elf).unwrap().zone,
        Zone::Exile,
        "1/1 killed directly by Yamabushi's Storm is exiled instead of dying"
    );
    assert_eq!(
        engine.state().object(p1_bears).unwrap().zone,
        Zone::Battlefield
    );
    assert_eq!(engine.state().object(p1_bears).unwrap().damage, 1);

    // 2. Finish off P1's Bears later this turn with Shock -> still exiled!
    tap_mana_where(&mut engine, p0, |id| id == mtns[2]);
    cast_with_floating(&mut engine, p0, index::SHOCK);
    aim_at(&mut engine, p0, p1_bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(p1_bears).unwrap().zone,
        Zone::Exile,
        "creature damaged by Yamabushi's Storm that dies later this turn is exiled"
    );

    // 3. A creature entering AFTER resolution and dying this turn goes to graveyard.
    cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
    pass_until(&mut engine, stack_is_empty);
    let thopter = on_battlefield(&engine, p0, index::ORNITHOPTER).unwrap();

    tap_mana_where(&mut engine, p0, |id| id == mtns[3]);
    cast_with_floating(&mut engine, p0, index::SHOCK);
    aim_at(&mut engine, p0, thopter);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(thopter).unwrap().zone,
        Zone::Graveyard,
        "creature not dealt damage by Yamabushi's Storm dies to graveyard normally"
    );
}
