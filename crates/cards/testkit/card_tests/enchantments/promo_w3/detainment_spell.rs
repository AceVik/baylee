//! `cards/2005/src/psal/detainment_spell.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn detainment_spell() -> CardIndex {
    card_index("b46526af-6b88-42c4-b317-4b499f151ff0")
}

fn goblin_cannon() -> CardIndex {
    card_index("c939e74d-4206-4ad1-bdaa-84103db0ac41")
}

/// `Detainment Spell` ({W}, Enchantment — Aura):
/// Prevents enchanted creature from activating abilities (including mana
/// abilities) and can move onto another creature for `{1}{W}`.
#[test]
fn detainment_spell_locks_activated_abilities_and_reattaches() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains()])
        .battlefield(1, &[llanowar_elves(), earth_elemental(), goblin_cannon()])
        .hand(0, &[detainment_spell()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();
    let cannon = on_battlefield(&engine, p1, goblin_cannon()).unwrap();
    let plains_ids = all_on_battlefield(&engine, p0, plains());

    tap_mana_where(&mut engine, p0, |id| id == plains_ids[0]);
    cast_with_floating(&mut engine, p0, detainment_spell());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P1 cannot activate Elves's mana ability while Detainment Spell enchants it.
    reach_their_main_phase(&mut engine, p1);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(!legal.mana_abilities.contains(&elves));

    // P0 pays {1}{W} to move Detainment Spell onto Earth Elemental (also cannot target non-creature Cannon).
    reach_their_main_phase(&mut engine, p0);
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| {
        id == plains_ids[0] || id == plains_ids[1]
    });
    activate(&mut engine, p0, detainment_spell(), 2);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&elemental));
    assert!(!options.contains(&cannon));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elemental],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let spell = on_battlefield(&engine, p0, detainment_spell()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, spell), Some(elemental));

    reach_their_main_phase(&mut engine, p1);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(legal.abilities.contains(&(elves, 0)));
}
