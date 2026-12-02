//! Behavioral tests for Mindwrack Liege.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mindwrack_liege() -> CardIndex {
    card_index("c24b3135-5f23-461c-9e57-de747ca8978a")
}

fn merrow_levitator() -> CardIndex {
    card_index("a4154dac-3f6d-4f8f-a769-9f5b8acecda7")
}

fn noggle_hedge_mage() -> CardIndex {
    card_index("16069935-4aeb-481f-98f2-46387775540f")
}

#[test]
fn mindwrack_liege_buffs_other_blue_or_red_creatures_and_drops_from_hand() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                mindwrack_liege(),
                noggle_hedge_mage(),
                gray_ogre(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[merrow_levitator(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let liege = on_battlefield(&engine, p0, mindwrack_liege()).expect("liege on board");
    let ur_ally = on_battlefield(&engine, p0, noggle_hedge_mage()).expect("blue/red ally");
    let red_ally = on_battlefield(&engine, p0, gray_ogre()).expect("red ally");
    let red_opp = on_battlefield(&engine, p1, gray_ogre()).expect("opp red ogre");

    // 4/4 Liege excludes itself; mono-red gets +1/+1; blue+red gets +2/+2.
    assert_eq!(pt(&engine, liege), (4, 4));
    assert_eq!(pt(&engine, ur_ally), (4, 4));
    assert_eq!(pt(&engine, red_ally), (3, 3));
    assert_eq!(pt(&engine, red_opp), (2, 2));

    // Activate ability 2 ({U/R}^4) to put blue Merrow Levitator onto battlefield.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, mindwrack_liege(), 2);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let lev_hand = in_hand(&engine, p0, merrow_levitator()).expect("levitator in hand");
    let elf_hand = in_hand(&engine, p0, llanowar_elves()).expect("green elf in hand");
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected hand drop options");
    };
    assert!(options.contains(&lev_hand));
    assert!(!options.contains(&elf_hand), "green elf is not blue or red");

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![lev_hand],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // 2/3 Merrow Levitator enters with +1/+1 -> 3/4.
    let lev = on_battlefield(&engine, p0, merrow_levitator()).expect("levitator dropped");
    assert_eq!(pt(&engine, lev), (3, 4));
}
