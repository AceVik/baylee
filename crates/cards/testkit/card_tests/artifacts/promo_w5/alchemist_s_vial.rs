//! `cards/artifacts/.../alchemist_s_vial.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn alchemist_s_vial() -> CardIndex {
    card_index("f574bd9f-4246-42cb-bf4e-d2888daa44c9")
}

/// ETB draws a card, and `{1}, {T}`, Sacrifice stops target creature from
/// attacking or blocking this turn.
#[test]
fn alchemist_s_vial_draws_on_etb_and_locks_combat() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[gray_ogre(), plains(), plains(), plains()])
        .battlefield(1, &[hill_giant()])
        .hand(0, &[alchemist_s_vial()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    let two_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    cast_with_floating(&mut engine, p0, alchemist_s_vial());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
    let vial = on_battlefield(&engine, p0, alchemist_s_vial()).expect("Vial on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    // Sacrifice Vial targeting p1's Hill Giant so it cannot block this turn.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, alchemist_s_vial(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(vial).unwrap().zone, Zone::Graveyard);
    assert!(keywords(&engine, opp_giant).contains(KeywordSet::CANT_ATTACK));
    assert!(keywords(&engine, opp_giant).contains(KeywordSet::CANT_BLOCK));

    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    assert!(!blocks.iter().any(|opt| opt.blocker == opp_giant));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // Next turn p1 cannot attack with Hill Giant while lock lasts only until end of turn.
    reach_their_main_phase(&mut engine, p1);
    assert!(!keywords(&engine, opp_giant).contains(KeywordSet::CANT_ATTACK));
}
