//! `Brave the Elements` — `{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn brave_the_elements() -> CardIndex {
    card_index("9d73a51a-1c8e-40cd-8124-aeff406a0884")
}

/// Oracle: "Choose a color. White creatures you control gain protection from the
/// chosen color until end of turn."
#[test]
fn brave_the_elements_protects_only_your_white_creatures_from_chosen_color() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[brave_the_elements()])
        .battlefield(0, &[plains(), index::ELITE_VANGUARD, index::GRIZZLY_BEARS])
        .battlefield(1, &[index::RAGING_GOBLIN, index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let goblin = on_battlefield(&engine, p1, index::RAGING_GOBLIN).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, brave_the_elements());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Attack with white Elite Vanguard (protected from red) and green Grizzly Bears (not white):
    // Red defenders can legally block Grizzly Bears, but NOT Elite Vanguard.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (vanguard, Defender::Player(p1)),
                    (bears, Defender::Player(p1)),
                ],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers {
        blockers: options, ..
    } = engine.pending()
    else {
        panic!("expected blocker offer");
    };
    let giant_opt = options.iter().find(|o| o.blocker == giant).unwrap();
    assert!(
        !giant_opt.attackers.contains(&vanguard),
        "red Hill Giant cannot block white creature with protection from red"
    );
    assert!(
        giant_opt.attackers.contains(&bears),
        "nonwhite Grizzly Bears did NOT gain protection from red"
    );
    let goblin_opt = options.iter().find(|o| o.blocker == goblin).unwrap();
    assert!(!goblin_opt.attackers.contains(&vanguard));

    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(life_of(&engine, p1), 16, "2 + 2 unblocked damage");
    // Advance through P1's turn and back to P0's turn so Elite Vanguard untaps, then P1 attacks.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);

    // On P1's turn, protection from red has expired so Hill Giant deals lethal if Vanguard blocks.
    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(vanguard, giant)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Graveyard,
        "protection wore off at EOT, so Hill Giant kills blocking Elite Vanguard"
    );
}
