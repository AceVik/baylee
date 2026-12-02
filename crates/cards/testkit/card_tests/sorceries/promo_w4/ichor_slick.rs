//! `cards/sorceries/promo_w4/ichor_slick.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "7a36fc2e-bb02-4222-a335-4c80e380e690"
fn ichor_slick() -> CardIndex {
    card_index("7a36fc2e-bb02-4222-a335-4c80e380e690")
}

/// `Ichor Slick` (`{2}{B}`): gives target creature `-3/-3` until end of turn,
/// wearing off at cleanup.
#[test]
fn ichor_slick_shrinks_target_creature_until_end_of_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .battlefield(1, &[fangren_hunter()])
        .hand(0, &[ichor_slick()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hunter = on_battlefield(&engine, p1, fangren_hunter()).unwrap();

    cast_from_hand(&mut engine, p0, ichor_slick());
    aim_at(&mut engine, p0, hunter);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, hunter), (1, 1));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, hunter), (4, 4), "-3/-3 wore off at end of turn");
}

/// Cycling `{2}` into Madness `{3}{B}`: cycling `Ichor Slick` discards it into
/// exile so you can cast it for `{3}{B}` via Madness and still draw a card.
#[test]
fn ichor_slick_cycles_into_its_own_madness_cast() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp(), swamp()])
        .battlefield(1, &[index::HILL_GIANT])
        .hand(0, &[ichor_slick()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let slick = in_hand(&engine, p0, ichor_slick()).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let lib_before = library_size(&engine, p0);

    // Float 6 {B}: {2} pays Cycling, leaving {3}{B} floating for Madness.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, ichor_slick(), 0);
    assert_eq!(
        engine.state().object(slick).unwrap().zone,
        Zone::Exile,
        "discarding for cycling sends Ichor Slick into exile via Madness"
    );

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::Madness { card },
                ..
            } if *player == p0 && *card == slick
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p1, index::HILL_GIANT).is_some(),
        "madness-cast Ichor Slick killed 3/3 Hill Giant"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        1,
        "cycling still drew a card"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(engine.state().object(slick).unwrap().zone, Zone::Graveyard);
}
