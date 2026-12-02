//! `cards/artifacts/.../shield_of_the_avatar.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn shield_of_the_avatar() -> CardIndex {
    card_index("a4433da6-78b7-4669-a0dd-e7ea9672b0bc")
}

/// Prevents X damage from each source that would deal damage to equipped
/// creature, where X is the number of creatures you control.
#[test]
fn shield_of_the_avatar_prevents_damage_equal_to_creatures_you_control() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                shield_of_the_avatar(),
                gray_ogre(),
                llanowar_elves(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[gray_ogre(), hill_giant()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    // Equip {2} onto Gray Ogre (2/2). p0 controls 2 creatures -> prevents 2 damage.
    let two_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    activate(&mut engine, p0, shield_of_the_avatar(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Bolt deals 3 -> prevents 2 (not counting p1's creatures) -> only 1 damage marked; 2/2 survives!
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(ogre).unwrap().zone, Zone::Battlefield);
    assert_eq!(engine.state().object(ogre).unwrap().damage, 1);
}
