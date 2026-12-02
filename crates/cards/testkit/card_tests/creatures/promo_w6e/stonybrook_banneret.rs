//! `crates/cards/sets/2008/src/mor/stonybrook_banneret.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stonybrook_banneret() -> CardIndex {
    card_index("0d6202c7-b19c-429a-85c4-332024381dd7")
}

fn inspired_sprite() -> CardIndex {
    card_index("c3700173-d23a-4b73-b710-72aae82f0dfd")
}

#[test]
fn stonybrook_banneret_has_islandwalk_and_reduces_wizard_costs() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, island())
            .battlefield(0, &[stonybrook_banneret()])
            .battlefield(1, &[island(), serra_angel()])
            .hand(0, &[inspired_sprite()]),
    );
    let banneret = on_battlefield(&e, p0, stonybrook_banneret()).expect("Banneret");
    {
        let pool = &mut e.dev_state_mut(p0).unwrap().players[0].mana_pool;
        pool.add(ManaColor::Blue, 1);
        pool.add(ManaColor::Colorless, 2);
    }
    e.refresh_offer();
    cast_with_floating(&mut e, p0, inspired_sprite());
    pass_until(&mut e, stack_is_empty);
    assert!(on_battlefield(&e, p0, inspired_sprite()).is_some());
    assert_eq!(e.state().players[0].mana_pool.total(), 0);

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(banneret, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        panic!("expected ChooseBlockers, got {:?}", e.pending());
    };
    assert!(blockers.is_empty());
}
