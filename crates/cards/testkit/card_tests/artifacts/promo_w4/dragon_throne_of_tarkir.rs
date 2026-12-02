//! `cards/artifacts/.../dragon_throne_of_tarkir.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dragon_throne_of_tarkir() -> CardIndex {
    card_index("93e40d56-18fd-42e1-a598-636aab79b836")
}

/// Equip `{3}` grants defender and `{2}, {T}` pumping *other* creatures you
/// control by `+X/+X` and giving them trample where X is the bearer's power.
#[test]
fn dragon_throne_grants_defender_and_pumps_other_creatures_by_bearers_power() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                dragon_throne_of_tarkir(),
                hill_giant(),
                llanowar_elves(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, hill_giant()).expect("Hill Giant on board");
    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves on board");

    // Equip {3} onto Hill Giant (3/3): gains Defender.
    let equip_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(3).collect();
    tap_mana_where(&mut engine, p0, |id| equip_lands.contains(&id));
    activate(&mut engine, p0, dragon_throne_of_tarkir(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, giant).contains(KeywordSet::DEFENDER));

    // Activate granted `{2}, {T}` ability on Hill Giant -> Elves get +3/+3 & Trample, Giant does not.
    let granted = baylee_engine::choice::granted_ability(0);
    tap_all_mana(&mut engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: giant,
                ability_index: granted,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, giant));
    assert_eq!(pt(&engine, giant), (3, 3));
    assert_eq!(pt(&engine, elves), (4, 4));
    assert!(keywords(&engine, elves).contains(KeywordSet::TRAMPLE));
}
