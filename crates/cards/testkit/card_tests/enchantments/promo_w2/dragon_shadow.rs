//! `cards/2003/src/scg/dragon_shadow.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dragon_shadow() -> CardIndex {
    card_index("c9708a12-96b5-43c1-ac2d-d6dc6b03beb7")
}

/// `Dragon Shadow` ({1}{B}, Enchantment — Aura):
/// Grants +1/+0 and fear (only black or artifact creatures may block), ignores
/// MV < 6, and returns from graveyard attached when an MV 6+ creature enters.
#[test]
fn dragon_shadow_grants_fear_plus_one_zero_and_returns_on_mv_six_plus() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                forest(),
                forest(),
                forest(),
                mountain(),
                mountain(),
                llanowar_elves(),
            ],
        )
        .battlefield(1, &[grizzly_bears(), ornithopter()])
        .hand(
            0,
            &[
                dragon_shadow(),
                shock(),
                earth_elemental(),
                rootbreaker_wurm(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let swamps = all_on_battlefield(&engine, p0, swamp());
    tap_mana_where(&mut engine, p0, |id| swamps.contains(&id));
    cast_with_floating(&mut engine, p0, dragon_shadow());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Send Dragon Shadow to graveyard via Shock on Elves.
    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| id == mountains[0]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, dragon_shadow()).is_some());

    // MV 5 Earth Elemental does not return Shadow; MV 7 Rootbreaker Wurm does.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    let forests = all_on_battlefield(&engine, p0, forest());
    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| {
        id == mountains[0] || id == mountains[1] || forests.contains(&id)
    });
    cast_with_floating(&mut engine, p0, earth_elemental());
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, dragon_shadow()).is_some());

    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, rootbreaker_wurm());
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let wurm = on_battlefield(&engine, p0, rootbreaker_wurm()).unwrap();
    let shadow = on_battlefield(&engine, p0, dragon_shadow()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, shadow), Some(wurm));
    assert_eq!(pt(&engine, wurm), (7, 6));
    assert!(keywords(&engine, wurm).contains(KeywordSet::FEAR));
}

/// Fear rejects green blockers (`Grizzly Bears`) while allowing artifact (`Ornithopter`).
#[test]
fn dragon_shadow_fear_blocks_green_defender_but_allows_artifact() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), grizzly_bears()])
        .battlefield(1, &[llanowar_elves(), ornithopter()])
        .hand(0, &[dragon_shadow()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let thopter = on_battlefield(&engine, p1, ornithopter()).unwrap();

    cast_from_hand(&mut engine, p0, dragon_shadow());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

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
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(elves, bears)],
                },
            )
            .is_err()
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(thopter, bears)],
            },
        )
        .expect("artifact creature can block a fear attacker");
}
