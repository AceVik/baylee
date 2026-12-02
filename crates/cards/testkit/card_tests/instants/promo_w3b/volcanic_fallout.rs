//! `Volcanic Fallout` — `{1}{R}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn volcanic_fallout() -> CardIndex {
    card_index("bd6ce147-c991-40ac-b276-65b630fad8b6")
}

/// Oracle: "This spell can't be countered.
/// Volcanic Fallout deals 2 damage to each creature and each player."
#[test]
fn volcanic_fallout_cannot_be_countered_and_deals_two_to_all_creatures_and_players() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[volcanic_fallout()])
        .hand(1, &[counterspell()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), index::ELITE_VANGUARD],
        )
        .battlefield(
            1,
            &[island(), island(), index::GRIZZLY_BEARS, index::HILL_GIANT],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, volcanic_fallout());
    let fallout_stack = on_stack(&engine, volcanic_fallout()).unwrap();

    // P0 passes priority; P1 casts Counterspell targeting Volcanic Fallout.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
    );
    cast_from_hand(&mut engine, p1, counterspell());
    aim_at(&mut engine, p1, fallout_stack);

    pass_until(&mut engine, stack_is_empty);

    // Counterspell fizzled/failed to counter, so Volcanic Fallout resolved cleanly.
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, fallout_stack),
        Zone::Graveyard
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Graveyard
    );
    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Battlefield);
    assert_eq!(partials_w1b_kit::damage_on(&engine, giant), 2);
    assert_eq!(life_of(&engine, p0), 18);
    assert_eq!(life_of(&engine, p1), 18);
}
