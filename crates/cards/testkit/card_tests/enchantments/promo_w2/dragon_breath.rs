//! `cards/2003/src/scg/dragon_breath.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dragon_breath() -> CardIndex {
    card_index("3535daf2-7dce-4fda-92ce-ad2a1ee95197")
}

/// `Dragon Breath` ({1}{R}, Enchantment — Aura):
/// Grants haste and `{R}: Enchanted creature gets +1/+0 until end of turn`.
#[test]
fn dragon_breath_grants_haste_and_firebreathing() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), forest(), forest()])
        .hand(0, &[grizzly_bears(), dragon_breath()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Grizzly Bears (normally summoning sick), attach Dragon Breath, pump +1/+0, attack!
    let forests = all_on_battlefield(&engine, p0, forest());
    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| id == forests[0] || id == mountains[0]);
    cast_with_floating(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();

    tap_mana_where(&mut engine, p0, |id| id == forests[1] || id == mountains[1]);
    cast_with_floating(&mut engine, p0, dragon_breath());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    tap_mana_where(&mut engine, p0, |id| id == mountains[2]);
    activate(&mut engine, p0, dragon_breath(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, bears).contains(KeywordSet::HASTE));
    assert_eq!(pt(&engine, bears), (3, 2));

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
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p1), 17);
}

/// In the graveyard, `Dragon Breath` ignores MV < 6 entering and returns
/// attached when a creature with mana value 6 or greater enters.
#[test]
fn dragon_breath_returns_from_graveyard_for_mv_six_plus_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let hand0 = vec![
        dragon_breath(),
        earth_elemental(),
        rootbreaker_wurm(),
        forest(),
        forest(),
        forest(),
        forest(),
        forest(),
    ];
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &hand0)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Discard Dragon Breath at Turn 1 cleanup.
    let breath_in_hand = in_hand(&engine, p0, dragon_breath()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::DiscardChoice { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![breath_in_hand],
            },
        )
        .unwrap();

    // MV 5 Earth Elemental does not trigger return from graveyard.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    let mountains = all_on_battlefield(&engine, p0, mountain());
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| {
        id == mountains[0]
            || id == mountains[1]
            || id == forests[0]
            || id == forests[1]
            || id == forests[2]
    });
    cast_with_floating(&mut engine, p0, earth_elemental());
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, dragon_breath()).is_some());

    // MV 7 Rootbreaker Wurm triggers graveyard return attached with haste.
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
    let breath = on_battlefield(&engine, p0, dragon_breath()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, breath), Some(wurm));
    assert!(keywords(&engine, wurm).contains(KeywordSet::HASTE));
}
