//! `cards/artifacts/.../lashwrithe.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lashwrithe() -> CardIndex {
    card_index("066ba81e-b32d-4808-97ab-0b5f52d557e4")
}

/// Living weapon creates an attached Germ boosted by your Swamps (ignoring
/// opponent's Swamps), and Equip `{B/P}{B/P}` can be paid with 4 life when
/// no black mana is available.
#[test]
fn lashwrithe_living_weapon_counts_only_your_swamps_and_equips_for_life() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), plains(), plains(), gray_ogre()])
        .battlefield(1, &[swamp()])
        .hand(0, &[lashwrithe()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Tap the two Swamps plus two Plains to cast Lashwrithe; leave no {B} open.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, lashwrithe());
    pass_until(&mut engine, stack_is_empty);

    let writhe = on_battlefield(&engine, p0, lashwrithe()).expect("Lashwrithe on board");
    let germ = tokens_of(&engine, p0)[0];
    assert_eq!(
        engine.state().object(writhe).unwrap().attached_to,
        Some(germ)
    );
    // 0/0 + 2 Swamps you control = 2/2 (p1's Swamp ignored).
    assert_eq!(pt(&engine, germ), (2, 2));

    // Activate Equip {B/P}{B/P} with zero mana -> pays 4 life directly.
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let life_before = engine.state().players[0].life;
    activate(&mut engine, p0, lashwrithe(), 1);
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

    assert_eq!(engine.state().players[0].life, life_before - 4);
    assert_eq!(
        engine.state().object(writhe).unwrap().attached_to,
        Some(ogre)
    );
    assert_eq!(pt(&engine, ogre), (4, 4));
    assert!(tokens_of(&engine, p0).is_empty());
}

/// When `{B}` mana is floating alongside life, Phyrexian equip offers the choice
/// to pay black mana instead of life.
#[test]
fn lashwrithe_equip_accepts_black_mana_without_life_loss() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[lashwrithe(), gray_ogre(), swamp(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, lashwrithe(), 1);
    // Two Phyrexian pips with both {B} and life available -> decline life on both.
    for _ in 0..2 {
        let Pending::YesNo {
            prompt: YesNoPrompt::PayLife { amount: 2, .. },
            ..
        } = engine.pending().clone()
        else {
            panic!("expected Phyrexian life prompt, got {:?}", engine.pending());
        };
        engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    }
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

    assert_eq!(engine.state().players[0].life, 20);
    assert_eq!(pt(&engine, ogre), (4, 4));
}
