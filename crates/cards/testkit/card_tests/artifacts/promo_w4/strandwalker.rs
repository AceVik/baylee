//! `cards/artifacts/.../strandwalker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn strandwalker() -> CardIndex {
    card_index("55a4b186-c6d4-4b08-bf45-481429693948")
}

/// Living weapon creates an attached 0/0 Germ buffed to 2/4 with reach (able
/// to block flyers), and Equip `{4}` moves `+2/+4` and reach to another creature.
#[test]
fn strandwalker_living_weapon_blocks_flyer_with_reach_and_equips() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                gray_ogre(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[air_elemental()])
        .hand(0, &[strandwalker()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, strandwalker());
    pass_until(&mut engine, stack_is_empty);

    let walker = on_battlefield(&engine, p0, strandwalker()).expect("Strandwalker on board");
    let germ = tokens_of(&engine, p0)[0];
    assert_eq!(
        engine.state().object(walker).unwrap().attached_to,
        Some(germ)
    );
    assert_eq!(pt(&engine, germ), (2, 4));
    assert!(keywords(&engine, germ).contains(KeywordSet::REACH));

    // On p1's turn, flying Air Elemental attacking can be blocked by the Germ with reach.
    let opp_flyer = on_battlefield(&engine, p1, air_elemental()).expect("Air Elemental on board");
    reach_their_main_phase(&mut engine, p1);
    let blocks = attack_and_collect_blocks(&mut engine, opp_flyer, p0);
    assert!(
        blocks
            .iter()
            .any(|opt| opt.blocker == germ && opt.attackers.contains(&opp_flyer))
    );
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // Back on p0 turn: Equip {4} onto Gray Ogre -> 4/6 with reach, Germ dies.
    assert!(walk_to_own_main(&mut engine, p0));
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, strandwalker(), 1);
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

    assert_eq!(
        engine.state().object(walker).unwrap().attached_to,
        Some(ogre)
    );
    assert_eq!(pt(&engine, ogre), (4, 6));
    assert!(keywords(&engine, ogre).contains(KeywordSet::REACH));
    assert!(tokens_of(&engine, p0).is_empty());
}
