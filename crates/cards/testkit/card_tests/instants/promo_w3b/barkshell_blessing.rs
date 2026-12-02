//! `Barkshell Blessing` — `{G/W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn barkshell_blessing() -> CardIndex {
    card_index("baf3d4d9-0590-4d94-8f4e-1e726194b920")
}

/// Oracle: "Target creature gets +2/+2 until end of turn.
/// Conspire (As you cast this spell, you may tap two untapped creatures you control
/// that share a color with it. When you do, copy it and you may choose a new target
/// for the copy.)"
#[test]
fn barkshell_blessing_pumps_two_creatures_via_conspire_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[barkshell_blessing()])
        .battlefield(
            0,
            &[
                forest(),
                index::LLANOWAR_ELVES,
                index::ELITE_VANGUARD,
                index::GRIZZLY_BEARS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, index::LLANOWAR_ELVES).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();

    let my_forest = on_battlefield(&engine, p0, forest()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: my_forest })
        .unwrap();
    let spell = in_hand(&engine, p0, barkshell_blessing()).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: spell })
        .unwrap();

    let mut targeted_original = false;
    partials_w1b_kit::drive(
        &mut engine,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::YesNo {
                prompt: YesNoPrompt::Conspire,
                ..
            }
            | Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            } => Some(PlayerAction::YesNo(true)),
            Pending::ChooseTargets { .. } => {
                if targeted_original {
                    Some(PlayerAction::ChooseTargets {
                        objects: vec![vanguard],
                        players: vec![],
                    })
                } else {
                    targeted_original = true;
                    Some(PlayerAction::ChooseTargets {
                        objects: vec![bears],
                        players: vec![],
                    })
                }
            }
            Pending::ChooseCards { options, min, .. } => {
                let pick = options.iter().copied().take(usize::from(*min)).collect();
                Some(PlayerAction::ChooseObjects { objects: pick })
            }
            _ => None,
        },
    );

    assert!(is_tapped(&engine, elves));
    assert!(is_tapped(&engine, vanguard));
    assert_eq!(
        pt(&engine, bears),
        (4, 4),
        "original +2/+2 on 2/2 Grizzly Bears"
    );
    assert_eq!(
        pt(&engine, vanguard),
        (4, 3),
        "conspire copy +2/+2 on 2/1 Elite Vanguard"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, vanguard), (2, 1));
}
