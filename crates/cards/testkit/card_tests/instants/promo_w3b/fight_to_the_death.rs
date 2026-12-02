//! `Fight to the Death` — `{R}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fight_to_the_death() -> CardIndex {
    card_index("7f885ffc-7245-4f00-a903-6e088007c635")
}

/// Oracle: "Destroy all blocking creatures and all blocked creatures."
#[test]
fn fight_to_the_death_destroys_only_blocking_and_blocked_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[fight_to_the_death()])
        .battlefield(
            0,
            &[mountain(), plains(), index::CRAW_WURM, index::HILL_GIANT],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wurm = on_battlefield(&engine, p0, index::CRAW_WURM).unwrap();
    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();

    // Attack with both Craw Wurm and Hill Giant.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(wurm, Defender::Player(p1)), (giant, Defender::Player(p1))],
            },
        )
        .unwrap();

    // P1 blocks ONLY Craw Wurm with Grizzly Bears, leaving Hill Giant unblocked and Lions back.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bears, wurm)],
            },
        )
        .unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine, p0, fight_to_the_death());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, wurm),
        Zone::Graveyard,
        "blocked Craw Wurm is destroyed"
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, bears),
        Zone::Graveyard,
        "blocking Grizzly Bears is destroyed"
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, giant),
        Zone::Battlefield,
        "unblocked attacking Hill Giant survives"
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, lions),
        Zone::Battlefield,
        "non-blocking Savannah Lions survives"
    );
}
