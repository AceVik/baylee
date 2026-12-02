//! `Spare from Evil` — `{1}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn spare_from_evil() -> CardIndex {
    card_index("557cc9a7-c8cc-4823-b108-2dfe648c789d")
}

/// Oracle: "Creatures you control gain protection from non-Human creatures until end of turn."
#[test]
fn spare_from_evil_blocks_non_human_blockers_but_allows_humans_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[spare_from_evil()])
        .battlefield(0, &[plains(), plains(), index::HILL_GIANT])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let opp_vanguard = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();

    cast_from_hand(&mut engine, p0, spare_from_evil());
    pass_until(&mut engine, stack_is_empty);

    partials_w1b_kit::declare_attack(&mut engine, &[giant], p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(opp_bears, giant)],
                },
            )
            .is_err(),
        "non-Human Bear cannot block creature with protection from non-Human creatures"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_vanguard, giant)],
            },
        )
        .expect("Human Soldier Vanguard can still legally block");

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    partials_w1b_kit::declare_attack(&mut engine, &[giant], p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_bears, giant)],
            },
        )
        .expect("protection wore off at end of turn so Bear can block next turn");
}
