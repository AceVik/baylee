//! `Ajani's Presence` — `{W}` instant with strive `{2}{W}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ajanis_presence() -> CardIndex {
    card_index("925a0b9b-a1fa-4aad-89d9-e2698ac3582f")
}

/// Oracle: "Strive — This spell costs {2}{W} more to cast for each target beyond the first.
/// Any number of target creatures each get +1/+1 and gain indestructible until end of turn."
#[test]
fn ajanis_presence_strives_pumps_and_grants_indestructible_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[ajanis_presence()])
        .hand(1, &[lightning_bolt()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                index::ELITE_VANGUARD,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, ajanis_presence());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![vanguard, bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, vanguard), (3, 2));
    assert!(keywords(&engine, vanguard).contains(KeywordSet::INDESTRUCTIBLE));
    assert_eq!(pt(&engine, bears), (3, 3));
    assert!(keywords(&engine, bears).contains(KeywordSet::INDESTRUCTIBLE));

    // Lethal 3 damage to 3/2 Elite Vanguard does not destroy it.
    partials_w1b_kit::let_the_engine_step(&mut engine);
    let mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    aim_at(&mut engine, p1, vanguard);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, index::ELITE_VANGUARD).is_some());
    assert_eq!(partials_w1b_kit::damage_on(&engine, vanguard), 3);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, vanguard), (2, 1));
    assert!(!keywords(&engine, vanguard).contains(KeywordSet::INDESTRUCTIBLE));
}
