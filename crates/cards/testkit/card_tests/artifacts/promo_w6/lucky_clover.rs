//! Lucky Clover behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lucky_clover() -> CardIndex {
    card_index("370d67f6-8d43-46ca-ae6c-00799bb0bd0c")
}

fn brazen_borrower() -> CardIndex {
    card_index("c7b044c3-3cfa-407e-bf20-2875e8e04b7b")
}

#[test]
fn lucky_clover_copies_adventure_instant_and_allows_retargeting() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                lucky_clover(),
                llanowar_elves(),
                island(),
                island(),
                island(),
            ],
        )
        .battlefield(1, &[ornithopter(), serra_angel()])
        .hand(0, &[brazen_borrower(), unsummon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thopter = on_battlefield(&engine, p1, ornithopter()).expect("Ornithopter on board");
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("Serra Angel on board");

    // Cast Petty Theft (Adventure face 1) targeting Ornithopter.
    let two_islands: Vec<ObjectId> = all_on_battlefield(&engine, p0, island())
        .into_iter()
        .take(2)
        .collect();
    tap_mana_where(&mut engine, p0, |id| two_islands.contains(&id));
    let card = in_hand(&engine, p0, brazen_borrower()).expect("Borrower in hand");
    engine
        .apply(p0, PlayerAction::CastSpell { card })
        .expect("cast Brazen Borrower");
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseCastMode, got {:?}", engine.pending());
    };
    let adventure = options
        .iter()
        .position(|o| matches!(o.kind, CastModeKind::Face(1)))
        .expect("Petty Theft Adventure offered");
    engine
        .apply(p0, PlayerAction::ChooseMode(adventure))
        .expect("choose Adventure mode");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![thopter],
                players: Vec::new(),
            },
        )
        .expect("target Ornithopter");

    // Lucky Clover triggers -> resolves copy and asks to choose new targets.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![angel],
                players: Vec::new(),
            },
        )
        .expect("retarget copy to Serra Angel");
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, ornithopter()).is_none());
    assert!(on_battlefield(&engine, p1, serra_angel()).is_none());
    assert!(in_hand(&engine, p1, ornithopter()).is_some());
    assert!(in_hand(&engine, p1, serra_angel()).is_some());

    // Normal non-Adventure instant (Unsummon) is NOT copied.
    let last_island: Vec<ObjectId> = all_on_battlefield(&engine, p0, island())
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .collect();
    tap_mana_where(&mut engine, p0, |id| last_island.contains(&id));
    cast_with_floating(&mut engine, p0, unsummon());
    let own_elves = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves on board");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![own_elves],
                players: Vec::new(),
            },
        )
        .expect("target own Elves");
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Stack).len(),
        1,
        "non-Adventure instant leaves only itself on the stack"
    );
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, llanowar_elves()).is_some());
}
