//! `Scar` — `{B/R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn scar() -> CardIndex {
    card_index("4eafe158-abff-43e9-aeae-596430c5ce21")
}

/// Oracle: "Put a -1/-1 counter on target creature."
#[test]
fn scar_places_persistent_minus_one_counter_with_black_or_red_mana() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[scar(), scar()])
        .battlefield(0, &[swamp(), mountain()])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();

    // First Scar with Swamp puts permanent -1/-1 counter on Grizzly Bears (2/2 -> 1/1).
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, scar());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (1, 1));
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::M1M1),
        1
    );

    // Second Scar with Mountain puts -1/-1 counter on 2/1 Elite Vanguard (2/1 -> 1/0, dies to SBA).
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, scar());
    aim_at(&mut engine, p0, vanguard);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Graveyard
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        pt(&engine, bears),
        (1, 1),
        "-1/-1 counter persists across turns"
    );
}
