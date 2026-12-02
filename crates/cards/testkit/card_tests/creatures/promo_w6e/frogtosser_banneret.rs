//! `crates/cards/sets/2008/src/mor/frogtosser_banneret.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn frogtosser_banneret() -> CardIndex {
    card_index("91ebedb5-cb5f-4c58-ad30-6c6b0a106aa0")
}

fn stinkdrinker_bandit() -> CardIndex {
    card_index("dadae60e-b91e-435f-85e0-518dfa419530")
}

#[test]
fn frogtosser_banneret_has_haste_and_reduces_goblin_and_rogue_costs() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[frogtosser_banneret()])
            .hand(0, &[stinkdrinker_bandit()]),
    );
    let banneret = on_battlefield(&e, p0, frogtosser_banneret()).expect("Banneret");
    assert!(keywords(&e, banneret).contains(KeywordSet::HASTE));

    {
        let pool = &mut e.dev_state_mut(p0).unwrap().players[0].mana_pool;
        pool.add(ManaColor::Black, 1);
        pool.add(ManaColor::Colorless, 2);
    }
    e.refresh_offer();
    cast_with_floating(&mut e, p0, stinkdrinker_bandit());
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, stinkdrinker_bandit()).is_some());
    assert_eq!(e.state().players[0].mana_pool.total(), 0);
}
