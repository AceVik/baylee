//! `cards/2001/src/pls/heroic_defiance.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn heroic_defiance() -> CardIndex {
    card_index("f6209f18-9f40-44b4-9a8c-3445eda89928")
}

/// `Heroic Defiance` ({1}{W}, Enchantment — Aura):
/// Enchanted creature gets +3/+3 unless it shares a color with the most common
/// color among all permanents (or a color tied for most common).
#[test]
fn heroic_defiance_pumps_only_when_no_most_common_color_is_shared() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                mountain(),
                mountain(),
                mountain(),
                forest(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[heroic_defiance(), gray_ogre(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| plains_ids.contains(&id));
    cast_with_floating(&mut engine, p0, heroic_defiance());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Colors on battlefield: W=1 (Defiance), G=1 (Bears), R=1 (P1 Gray Ogre) -> 3-way tie -> no +3/+3.
    assert_eq!(pt(&engine, bears), (2, 2));

    // Cast Gray Ogre -> R=2 > W=1, G=1 -> Bears (G) does not share sole leader R -> +3/+3 (5/5).
    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| mountains.contains(&id));
    cast_with_floating(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, bears), (5, 5));

    // Cast Llanowar Elves -> G=2 ties R=2 -> Bears shares tied-most-common G -> loses +3/+3 (2/2).
    let my_forest = on_battlefield(&engine, p0, forest()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == my_forest);
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, bears), (2, 2));
}
