//! `cards/2005/src/psal/guardian_s_magemark.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn guardian_s_magemark() -> CardIndex {
    card_index("95348ba4-038d-4f86-8be0-eb1a68a1f231")
}

/// `Guardian's Magemark` ({2}{W}, Flash Enchantment — Aura):
/// Can be cast with flash during combat, grants `+1/+1` to every enchanted
/// creature you control (including ones enchanted by other Auras), and ignores
/// unenchanted allies and enchanted opponent creatures.
#[test]
fn guardian_s_magemark_flashes_and_buffs_only_your_enchanted_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                grizzly_bears(),
                llanowar_elves(),
                gray_ogre(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[guardian_s_magemark(), holy_strength()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let p0_elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let p0_ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let p1_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let plains_ids = all_on_battlefield(&engine, p0, plains());

    // Enchant Elves with Holy Strength (+1/+2) -> 2/3.
    tap_mana_where(&mut engine, p0, |id| id == plains_ids[0]);
    cast_with_floating(&mut engine, p0, holy_strength());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Move to Combat (flash timing!) and flash Guardian's Magemark onto P1's Grizzly Bears.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    tap_mana_where(&mut engine, p0, |id| plains_ids[1..4].contains(&id));
    cast_with_floating(&mut engine, p0, guardian_s_magemark());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Elves (enchanted ally) -> 3/4 (+1/+2 + +1/+1); Ogre/Bears unenchanted -> base; P1 Bears -> base 2/2.
    assert_eq!(pt(&engine, p0_elves), (3, 4));
    assert_eq!(pt(&engine, p0_bears), (2, 2));
    assert_eq!(pt(&engine, p0_ogre), (2, 2));
    assert_eq!(pt(&engine, p1_bears), (2, 2));
}
