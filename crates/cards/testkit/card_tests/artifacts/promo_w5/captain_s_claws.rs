//! `cards/artifacts/.../captain_s_claws.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn captain_s_claws() -> CardIndex {
    card_index("4cacd7de-83ac-4767-b6f2-f5a89f04a0b9")
}

/// Equipped creature gets `+1/+0`, and whenever it attacks a 1/1 white Kor
/// Ally token enters tapped and attacking alongside it.
#[test]
fn captain_s_claws_pumps_and_creates_tapped_attacking_kor_ally() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[captain_s_claws(), gray_ogre(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, captain_s_claws(), 0);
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

    assert_eq!(pt(&engine, ogre), (3, 2));

    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    assert!(blocks.is_empty());

    let ally = tokens_of(&engine, p0)[0];
    assert!(is_tapped(&engine, ally));
    assert_eq!(pt(&engine, ally), (1, 1));

    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);

    // Gray Ogre (3) + Kor Ally (1) = 4 damage; Ally stays on battlefield after combat.
    assert_eq!(engine.state().players[1].life, 16);
    assert_eq!(engine.state().object(ally).unwrap().zone, Zone::Battlefield);
}
