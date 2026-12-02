//! `Artillerize` — `{3}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn artillerize() -> CardIndex {
    card_index("d14a8d90-13c0-4eb0-ab7b-86edb2c7fb96")
}

/// Oracle: "As an additional cost to cast this spell, sacrifice an artifact or creature.
/// Artillerize deals 5 damage to any target."
#[test]
fn artillerize_requires_sacrificing_artifact_or_creature_and_deals_five_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut empty_board = Duel::new(SEED, mountain())
        .hand(0, &[artillerize()])
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .start();
    keep_mulligans(&mut empty_board);
    reach_main_phase(&mut empty_board, p0);
    tap_all_mana(&mut empty_board, p0);
    let art_empty = in_hand(&empty_board, p0, artillerize()).unwrap();
    let Pending::Priority { legal, .. } = empty_board.pending() else {
        panic!("expected p0 priority");
    };
    assert!(
        !legal.castable.contains(&art_empty),
        "uncastable with neither an artifact nor a creature to sacrifice"
    );

    // With Sol Ring + Craw Wurm + opponent's Hill Giant: sacrifice Sol Ring and deal 5 to P1.
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[artillerize()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), sol_ring()],
        )
        .battlefield(1, &[index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    let wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();
    tap_all_mana(&mut engine, p0);
    let card_hand = in_hand(&engine, p0, artillerize()).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: card_hand })
        .unwrap();

    partials_w1b_kit::drive(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::ChooseCards {
                prompt: ChoicePrompt::CostSacrifice,
                options,
                ..
            } => {
                assert!(options.contains(&ring));
                assert!(!options.contains(&wurm));
                Some(PlayerAction::ChooseObjects {
                    objects: vec![ring],
                })
            }
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![wurm],
                players: vec![],
            }),
            _ => None,
        },
    );
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, ring), Zone::Graveyard);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, wurm),
        Zone::Graveyard,
        "5 damage kills 6/4 Craw Wurm"
    );
}
