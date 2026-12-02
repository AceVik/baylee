//! Behavioral test for `cards/enchantments/kindred/auras/mv_3/bound_in_silence.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bound_in_silence() -> CardIndex {
    card_index("b8cee34a-710d-4c09-b475-0e4754eccd66")
}

#[test]
fn bound_in_silence_has_kindred_rebel_types_and_prevents_attacking_and_blocking() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), grizzly_bears()])
        .hand(0, &[bound_in_silence()])
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let aura = cast_aura_on(&mut engine, p0, bound_in_silence(), angel);

    let chars = engine.state().object(aura).unwrap().characteristics();
    assert!(chars.types.contains(TypeSet::KINDRED));
    assert!(chars.types.contains(TypeSet::ENCHANTMENT));
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::REBEL)
    );
    assert!(keywords(&engine, angel).contains(KeywordSet::CANT_ATTACK));
    assert!(keywords(&engine, angel).contains(KeywordSet::CANT_BLOCK));

    // P0 attacks with Bears; bound Serra Angel cannot declare a block.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(angel, bears)],
                },
            )
            .is_err(),
        "bound creature cannot block"
    );
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(angel, Defender::Player(p0))],
                },
            )
            .is_err(),
        "bound creature cannot attack"
    );
}
