//! `Aethertow` — `{3}{W/U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn aethertow() -> CardIndex {
    card_index("dd0cac88-0a78-408f-8eb0-080f79150180")
}

/// Oracle: "Put target attacking or blocking creature on top of its owner's library.
/// Conspire (As you cast this spell, you may tap two untapped creatures you control
/// that share a color with it. When you do, copy it and you may choose a new target
/// for the copy.)"
#[test]
fn aethertow_puts_attackers_on_top_and_conspire_copies_to_tuck_two() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[aethertow()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                island(),
                island(),
                index::ELITE_VANGUARD,
                index::HORNED_TURTLE,
            ],
        )
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Move to P1's turn and declare two attackers (leaving Savannah Lions back at home).
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0)), (giant, Defender::Player(p0))],
            },
        )
        .unwrap();

    // P1 passes priority after attackers are declared so P0 can cast Aethertow.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    let ally_w = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let ally_u = on_battlefield(&engine, p0, index::HORNED_TURTLE).unwrap();
    let p1_lib_before = library_size(&engine, p1);

    tap_all_mana(&mut engine, p0);
    let spell = in_hand(&engine, p0, aethertow()).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: spell })
        .unwrap();

    let mut targeted_original = false;
    let mut saw_options = Vec::new();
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
            Pending::ChooseTargets { options, .. } => {
                if targeted_original {
                    Some(PlayerAction::ChooseTargets {
                        objects: vec![giant],
                        players: vec![],
                    })
                } else {
                    targeted_original = true;
                    saw_options = options.clone();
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

    assert!(saw_options.contains(&bears));
    assert!(saw_options.contains(&giant));
    assert!(
        !saw_options.contains(&lions),
        "non-attacking, non-blocking creatures cannot be targeted"
    );
    assert!(is_tapped(&engine, ally_w));
    assert!(is_tapped(&engine, ally_u));
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, bears),
        Zone::Library,
        "original spell tucked Grizzly Bears onto P1's library"
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, giant),
        Zone::Library,
        "conspire copy tucked Hill Giant onto P1's library"
    );
    let lib = partials_w1b_kit::library_of(&engine, p1);
    assert_eq!(lib.len(), p1_lib_before + 2);
    // Copy resolves first (putting giant on top), then original puts bears above giant.
    assert_eq!(lib[lib.len() - 1], bears);
    assert_eq!(lib[lib.len() - 2], giant);
}

/// Without tapping for conspire, only the single chosen blocking creature is tucked.
#[test]
fn aethertow_can_target_blocking_creature_without_conspire() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[aethertow()])
        .battlefield(
            0,
            &[plains(), plains(), plains(), plains(), index::CRAW_WURM],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wurm = on_battlefield(&engine, p0, index::CRAW_WURM).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(wurm, Defender::Player(p1))],
            },
        )
        .unwrap();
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

    cast_from_hand(&mut engine, p0, aethertow());
    let options = aim_at(&mut engine, p0, bears);
    assert!(options.contains(&bears));
    assert!(
        options.contains(&wurm),
        "attacker and blocker are both legal targets"
    );
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Library);
    assert_eq!(
        *partials_w1b_kit::library_of(&engine, p1).last().unwrap(),
        bears
    );
}
