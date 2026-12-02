//! `Puncture Bolt` — `{1}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn puncture_bolt() -> CardIndex {
    card_index("c8e53740-c633-42f8-9e02-3434d6dc0b30")
}

/// Oracle: "Puncture Bolt deals 1 damage to target creature. Put a -1/-1 counter
/// on that creature."
#[test]
fn puncture_bolt_deals_one_damage_and_places_persistent_minus_counter() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[puncture_bolt(), puncture_bolt()])
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // On 2/2 Grizzly Bears: 1 damage + one -1/-1 counter makes it 1/1 with 1 damage -> dies.
    cast_from_hand(&mut engine, p0, puncture_bolt());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Graveyard);

    // On 3/3 Hill Giant: becomes 2/2 with 1 damage; after cleanup, 2/2 persists with 0 damage.
    cast_from_hand(&mut engine, p0, puncture_bolt());
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Battlefield);
    assert_eq!(pt(&engine, giant), (2, 2));
    assert_eq!(partials_w1b_kit::damage_on(&engine, giant), 1);
    assert_eq!(
        engine
            .state()
            .object(giant)
            .unwrap()
            .counters
            .get(CounterKind::M1M1),
        1
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, giant), (2, 2));
    assert_eq!(partials_w1b_kit::damage_on(&engine, giant), 0);
}
