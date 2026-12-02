//! `cards/2004/src/5dn/stasis_cocoon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stasis_cocoon() -> CardIndex {
    card_index("ba11db54-149d-427e-b9ff-d1e29bbcbb11")
}

fn clockwork_beetle() -> CardIndex {
    card_index("7b9ddff4-82f5-4068-8105-116b8a6180d5")
}

fn goblin_cannon() -> CardIndex {
    card_index("c939e74d-4206-4ad1-bdaa-84103db0ac41")
}

/// `Stasis Cocoon` ({1}{W}, Enchantment — Aura):
/// Enchanted artifact can't attack or block (verified on `Clockwork Beetle`),
/// and neither mana (`Sol Ring`) nor non-mana (`Goblin Cannon`) activated
/// abilities can be activated.
#[test]
fn stasis_cocoon_locks_artifact_combat_and_all_activated_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[plains(), plains(), plains(), plains(), plains(), plains()],
        )
        .battlefield(
            1,
            &[
                sol_ring(),
                goblin_cannon(),
                clockwork_beetle(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[stasis_cocoon(), stasis_cocoon(), stasis_cocoon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let cannon = on_battlefield(&engine, p1, goblin_cannon()).unwrap();
    let beetle = on_battlefield(&engine, p1, clockwork_beetle()).unwrap();
    let plains_ids = all_on_battlefield(&engine, p0, plains());

    for (idx, host) in [ring, cannon, beetle].into_iter().enumerate() {
        let off = idx * 2;
        tap_mana_where(&mut engine, p0, |id| {
            id == plains_ids[off] || id == plains_ids[off + 1]
        });
        cast_with_floating(&mut engine, p0, stasis_cocoon());
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![host],
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }

    assert!(keywords(&engine, beetle).contains(KeywordSet::CANT_ATTACK));
    assert!(keywords(&engine, beetle).contains(KeywordSet::CANT_BLOCK));

    reach_their_main_phase(&mut engine, p1);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(!legal.mana_abilities.contains(&ring));
    assert!(!legal.abilities.iter().any(|&(src, _)| src == cannon));
}
