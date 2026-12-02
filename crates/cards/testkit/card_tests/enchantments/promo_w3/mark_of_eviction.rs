//! `cards/2005/src/rav/mark_of_eviction.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mark_of_eviction() -> CardIndex {
    card_index("d9193641-a7f4-40d3-ac62-15015acece4e")
}

/// `Mark of Eviction` ({U}, Enchantment — Aura):
/// At the beginning of your upkeep, returns enchanted creature and all Auras
/// attached to it (including `Mark of Eviction`) to their owners' hands.
#[test]
fn mark_of_eviction_bounces_host_and_all_attached_auras_on_upkeep() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), plains()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[mark_of_eviction(), holy_strength()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let my_island = on_battlefield(&engine, p0, island()).unwrap();
    let my_plains = on_battlefield(&engine, p0, plains()).unwrap();

    tap_mana_where(&mut engine, p0, |id| id == my_island);
    cast_with_floating(&mut engine, p0, mark_of_eviction());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    tap_mana_where(&mut engine, p0, |id| id == my_plains);
    cast_with_floating(&mut engine, p0, holy_strength());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P1's upkeep does not trigger Mark of Eviction (owned by P0).
    reach_their_main_phase(&mut engine, p1);
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());

    // P0's Turn 2 upkeep returns P1's Bears to P1's hand and both Auras to P0's hand.
    reach_their_main_phase(&mut engine, p0);
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_none());
    assert!(in_hand(&engine, p1, grizzly_bears()).is_some());
    assert!(in_hand(&engine, p0, mark_of_eviction()).is_some());
    assert!(in_hand(&engine, p0, holy_strength()).is_some());
}
