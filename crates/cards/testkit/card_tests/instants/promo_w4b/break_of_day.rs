//! `Break of Day` — `{1}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn break_of_day() -> CardIndex {
    card_index("59674589-b174-4150-b8d6-30d25c5ead4c")
}

/// Oracle: "Creatures you control get +1/+1 until end of turn.
/// Fateful hour — If you have 5 or less life, those creatures gain indestructible
/// until end of turn."
#[test]
fn break_of_day_grants_indestructible_only_at_five_or_less_life_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Above threshold (life = 6): +1/+1 only, no indestructible.
    let mut engine_hi = Duel::new(SEED, plains())
        .life(0, 6)
        .hand(0, &[break_of_day()])
        .battlefield(0, &[plains(), plains(), index::GRIZZLY_BEARS])
        .battlefield(1, &[index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine_hi);
    reach_main_phase(&mut engine_hi, p0);

    let bears_hi = on_battlefield(&engine_hi, p0, index::GRIZZLY_BEARS).unwrap();
    let van_hi = on_battlefield(&engine_hi, p1, index::ELITE_VANGUARD).unwrap();
    cast_from_hand(&mut engine_hi, p0, break_of_day());
    pass_until(&mut engine_hi, stack_is_empty);

    assert_eq!(pt(&engine_hi, bears_hi), (3, 3));
    assert!(!keywords(&engine_hi, bears_hi).contains(KeywordSet::INDESTRUCTIBLE));
    assert_eq!(pt(&engine_hi, van_hi), (2, 1));

    // At Fateful hour threshold (life = 5): +1/+1 AND indestructible until EOT.
    let mut engine_lo = Duel::new(SEED, plains())
        .life(0, 5)
        .hand(0, &[break_of_day(), index::VOLCANIC_FALLOUT])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                mountain(),
                mountain(),
                mountain(),
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine_lo);
    reach_main_phase(&mut engine_lo, p0);

    let van_lo = on_battlefield(&engine_lo, p0, index::ELITE_VANGUARD).unwrap();
    let bears_lo = on_battlefield(&engine_lo, p1, index::GRIZZLY_BEARS).unwrap();

    for id in engine_lo
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .clone()
    {
        if engine_lo
            .state()
            .object(id)
            .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == plains()))
        {
            engine_lo
                .apply(p0, PlayerAction::ActivateManaAbility { source: id })
                .unwrap();
        }
    }
    cast_with_floating(&mut engine_lo, p0, break_of_day());
    pass_until(&mut engine_lo, stack_is_empty);

    assert_eq!(pt(&engine_lo, van_lo), (3, 2));
    assert!(keywords(&engine_lo, van_lo).contains(KeywordSet::INDESTRUCTIBLE));
    assert_eq!(pt(&engine_lo, bears_lo), (2, 2));

    // Volcanic Fallout deals 2 damage to everything: kills P1's 2/2, while indestructible Vanguard survives!
    cast_from_hand(&mut engine_lo, p0, index::VOLCANIC_FALLOUT);
    pass_until(&mut engine_lo, stack_is_empty);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine_lo, bears_lo),
        Zone::Graveyard
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine_lo, van_lo),
        Zone::Battlefield
    );

    // Indestructible and +1/+1 expire at EOT.
    reach_their_main_phase(&mut engine_lo, p1);
    assert_eq!(pt(&engine_lo, van_lo), (2, 1));
    assert!(!keywords(&engine_lo, van_lo).contains(KeywordSet::INDESTRUCTIBLE));
}
