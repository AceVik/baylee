//! Behavioral test for `cards/enchantments/mv_4/leyline_of_lifeforce.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn leyline_of_lifeforce() -> CardIndex {
    card_index("997478aa-b790-4269-a626-abf0cb30fea0")
}

#[test]
fn leyline_of_lifeforce_starts_on_battlefield_and_prevents_countering_creature_spells() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[leyline_of_lifeforce(), grizzly_bears(), shock()])
        .battlefield(0, &[forest(), forest(), mountain()])
        .battlefield(1, &[island(), island(), island(), island()])
        .hand(1, &[counterspell(), counterspell()])
        .start();
    settle_leyline_start(&mut engine, p0, true);
    reach_main_phase(&mut engine, p0);
    assert!(on_battlefield(&engine, p0, leyline_of_lifeforce()).is_some());

    // 1. P0 casts Grizzly Bears; P1 attempts Counterspell -> Bears still resolves uncountered.
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    cast_with_floating(&mut engine, p0, grizzly_bears());
    let bears_stack = on_stack(&engine, grizzly_bears()).unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, counterspell());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![bears_stack],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        on_battlefield(&engine, p0, grizzly_bears()).is_some(),
        "creature spell cannot be countered while Leyline of Lifeforce is on the battlefield"
    );

    // 2. Noncreature spell (Shock) is still counterable by Counterspell.
    cast_from_hand(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    let shock_stack = on_stack(&engine, shock()).unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, counterspell());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![shock_stack],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, shock()).is_some());
    assert_eq!(life_of(&engine, p1), 20, "countered Shock dealt no damage");
}
