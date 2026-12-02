//! `Burn the Impure` — `{1}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn burn_the_impure() -> CardIndex {
    card_index("9503c801-eb6f-4f34-9062-c56105509b7b")
}

/// Oracle: "Burn the Impure deals 3 damage to target creature. If that creature has
/// infect, Burn the Impure deals 3 damage to that creature's controller."
#[test]
fn burn_the_impure_deals_three_to_creature_and_three_to_controller_only_if_infect() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[burn_the_impure(), burn_the_impure()])
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .battlefield(1, &[index::HILL_GIANT, index::ICHORCLAW_MYR])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let myr = on_battlefield(&engine, p1, index::ICHORCLAW_MYR).unwrap();

    // Target non-infect Hill Giant: dies to 3 damage, P1 takes 0 damage.
    cast_from_hand(&mut engine, p0, burn_the_impure());
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Graveyard);
    assert_eq!(life_of(&engine, p1), 20);

    // Target infect Ichorclaw Myr: dies to 3 damage AND P1 takes 3 damage.
    cast_from_hand(&mut engine, p0, burn_the_impure());
    aim_at(&mut engine, p0, myr);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, myr), Zone::Graveyard);
    assert_eq!(life_of(&engine, p1), 17);
}
