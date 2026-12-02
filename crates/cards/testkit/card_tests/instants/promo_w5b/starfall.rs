//! `Starfall` — `{4}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn starfall() -> CardIndex {
    card_index("b2c840a7-24b4-4ae3-a13f-ed524e18d488")
}

/// Oracle: "Starfall deals 3 damage to target creature. If that creature is an enchantment, Starfall deals 3 damage to that creature's controller."
#[test]
fn starfall_shocks_controller_for_three_only_if_target_is_enchantment() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Enchantment creature -> deals 3 to creature and 3 to its controller.
    let mut ench = Duel::new(SEED, mountain())
        .hand(0, &[starfall()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), mountain()],
        )
        .battlefield(1, &[index::LEAFCROWN_DRYAD])
        .start();
    keep_mulligans(&mut ench);
    reach_main_phase(&mut ench, p0);

    let dryad = on_battlefield(&ench, p1, index::LEAFCROWN_DRYAD).unwrap();
    cast_from_hand(&mut ench, p0, starfall());
    aim_at(&mut ench, p0, dryad);
    pass_until(&mut ench, stack_is_empty);
    assert!(in_graveyard(&ench, p1, index::LEAFCROWN_DRYAD).is_some());
    assert_eq!(life_of(&ench, p1), 17);

    // Non-enchantment creature -> deals 3 to creature only, 0 to controller.
    let mut plain = Duel::new(SEED, mountain())
        .hand(0, &[starfall()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), mountain()],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut plain);
    reach_main_phase(&mut plain, p0);

    let bears = on_battlefield(&plain, p1, index::GRIZZLY_BEARS).unwrap();
    cast_from_hand(&mut plain, p0, starfall());
    aim_at(&mut plain, p0, bears);
    pass_until(&mut plain, stack_is_empty);
    assert!(in_graveyard(&plain, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(life_of(&plain, p1), 20);
}
