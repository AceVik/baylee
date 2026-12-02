//! Behavioral test for `cards/enchantments/mv_2/freyalise_s_radiance.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn freyalise_s_radiance() -> CardIndex {
    card_index("d7f28d00-2ec3-4d4e-b3a6-89d33c66da28")
}

fn tap_combat_pair(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    defender: PlayerId,
    attackers: &[ObjectId],
) {
    pass_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == seat),
    );
    let pairs = attackers
        .iter()
        .map(|&id| (id, Defender::Player(defender)))
        .collect();
    engine
        .apply(seat, PlayerAction::DeclareAttackers { attackers: pairs })
        .unwrap();
}

#[test]
fn freyalise_s_radiance_keeps_snow_permanents_tapped_unless_cumulative_upkeep_unpaid() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                freyalise_s_radiance(),
                snow_covered_plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                ohran_frostfang(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[snow_covered_swamp(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, true);
    reach_main_phase(&mut engine, p0);

    let p0_snow_land = on_battlefield(&engine, p0, snow_covered_plains()).unwrap();
    let p0_snow_cr = on_battlefield(&engine, p0, ohran_frostfang()).unwrap();
    let p0_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let p1_snow = on_battlefield(&engine, p1, snow_covered_swamp()).unwrap();
    let p1_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();

    if !is_tapped(&engine, p0_snow_land) {
        engine
            .apply(
                p0,
                PlayerAction::ActivateManaAbility {
                    source: p0_snow_land,
                },
            )
            .unwrap();
    }
    tap_combat_pair(&mut engine, p0, p1, &[p0_snow_cr, p0_bears]);

    next_turn_main(&mut engine, p1);
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: p1_snow })
        .unwrap();
    tap_combat_pair(&mut engine, p1, p0, &[p1_ogre]);

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, true);
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0 && e.state().turn.phase == Phase::FirstMain
    });
    assert!(on_battlefield(&engine, p0, freyalise_s_radiance()).is_some());
    assert!(is_tapped(&engine, p0_snow_land), "snow land does not untap");
    assert!(
        is_tapped(&engine, p0_snow_cr),
        "snow creature does not untap"
    );
    assert!(
        !is_tapped(&engine, p0_bears),
        "non-snow Bears untaps normally"
    );

    next_turn_main(&mut engine, p1);
    assert!(
        is_tapped(&engine, p1_snow),
        "opponent snow land stays tapped"
    );
    assert!(
        !is_tapped(&engine, p1_ogre),
        "opponent non-snow creature untaps"
    );

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 5 && matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, false);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, freyalise_s_radiance()).is_some());

    next_turn_main(&mut engine, p1);
    assert!(
        !is_tapped(&engine, p1_snow),
        "snow permanent untaps once Radiance leaves"
    );
}
