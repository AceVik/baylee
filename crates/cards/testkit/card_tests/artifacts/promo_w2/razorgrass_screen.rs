#[allow(clippy::wildcard_imports)]
use super::*;

fn razorgrass_screen() -> CardIndex {
    card_index("1818324c-2738-42e2-a78b-63abf325d8e9")
}

#[test]
fn razorgrass_screen_defends_and_must_block_if_able() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[razorgrass_screen()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let screen = on_battlefield(&engine, p0, razorgrass_screen()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    assert!(keywords(&engine, screen).contains(KeywordSet::DEFENDER));

    // Defender cannot attack.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0)
    });
    let Pending::ChooseAttackers { attackers, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(!attackers.contains(&screen));
    engine
        .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();

    // Opponent attacks with Llanowar Elves -> Razorgrass Screen must block if able.
    let _ = attack_and_collect_blocks(&mut engine, elves, p0);
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::DeclareBlockers {
                    blockers: vec![]
                }
            )
            .is_err(),
        "must block each combat if able"
    );

    legends_kit::block(&mut engine, &[(screen, elves)]);
    legends_kit::through_combat(&mut engine);
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert!(in_graveyard(&engine, p0, razorgrass_screen()).is_some());
}
