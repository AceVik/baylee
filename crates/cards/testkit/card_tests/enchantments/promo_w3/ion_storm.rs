//! `cards/2004/src/5dn/ion_storm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ion_storm() -> CardIndex {
    card_index("448e0cf2-c97c-4dc0-96ef-91f1eb75d97c")
}

fn clockwork_beetle() -> CardIndex {
    card_index("7b9ddff4-82f5-4068-8105-116b8a6180d5")
}

fn tendo_ice_bridge() -> CardIndex {
    card_index("9e006a4b-8dde-4416-8cb4-8401562d0fd5")
}

fn activate_ion_storm(
    engine: &mut Engine<RegistryLookup>,
    p0: PlayerId,
    ability_idx: u32,
    counter_host: ObjectId,
    target_player: PlayerId,
) {
    activate(engine, p0, ion_storm(), ability_idx);
    for _ in 0..4 {
        match engine.pending().clone() {
            Pending::ChooseTargets { player, .. } if player == p0 => {
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![target_player],
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseCards {
                player,
                options,
                prompt: ChoicePrompt::CostRemoveCounter,
                ..
            } if player == p0 => {
                assert_eq!(options, vec![counter_host]);
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseObjects {
                            objects: vec![counter_host],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }
    pass_until(engine, stack_is_empty);
}

/// `Ion Storm` ({2}{R}, Enchantment):
/// `{1}{R}` plus removing a `+1/+1` counter (`Clockwork Beetle`) or charge
/// counter (`Tendo Ice Bridge`) from a permanent *you control* deals 2 damage
/// to any target, ignoring counters controlled by opponents.
#[test]
fn ion_storm_spends_own_p1p1_or_charge_counters_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                ion_storm(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[tendo_ice_bridge()])
        .hand(0, &[clockwork_beetle(), tendo_ice_bridge()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Opponent's charge counter cannot pay for Ion Storm (ability 1 illegal with only P1's Tendo).
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    let storm = on_battlefield(&engine, p0, ion_storm()).unwrap();
    assert!(!legal.abilities.contains(&(storm, 0)));
    assert!(!legal.abilities.contains(&(storm, 1)));

    // Deploy Clockwork Beetle (+1/+1 x2) and Tendo Ice Bridge (Charge x1).
    let mtns = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| id == mtns[0]);
    cast_with_floating(&mut engine, p0, clockwork_beetle());
    pass_until(&mut engine, stack_is_empty);
    let bridge = play_land(&mut engine, p0, tendo_ice_bridge());
    let beetle = on_battlefield(&engine, p0, clockwork_beetle()).unwrap();

    // Spend +1/+1 counter from Beetle -> 2 damage to P1 (20 -> 18).
    tap_mana_where(&mut engine, p0, |id| id == mtns[1] || id == mtns[2]);
    activate_ion_storm(&mut engine, p0, 0, beetle, p1);
    assert_eq!(life_of(&engine, p1), 18);
    assert_eq!(counters_on(&engine, beetle, CounterKind::P1P1), 1);

    // Spend Charge counter from Tendo Ice Bridge -> 2 damage to P1 (18 -> 16).
    tap_mana_where(&mut engine, p0, |id| id == mtns[3] || id == mtns[4]);
    activate_ion_storm(&mut engine, p0, 1, bridge, p1);
    assert_eq!(life_of(&engine, p1), 16);
    assert_eq!(counters_on(&engine, bridge, CounterKind::Charge), 0);
}
