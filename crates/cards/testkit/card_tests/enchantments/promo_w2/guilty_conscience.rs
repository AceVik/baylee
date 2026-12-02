//! `cards/2003/src/scg/guilty_conscience.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn guilty_conscience() -> CardIndex {
    card_index("a1439ace-5880-4fb8-a321-ec8063e7ed0e")
}

/// `Guilty Conscience` ({W}, Enchantment — Aura):
/// Whenever enchanted creature deals damage, `Guilty Conscience` deals that
/// much damage to that creature (2 damage kills a 2/2; 4 leaves a 4/5 alive).
#[test]
fn guilty_conscience_mirrors_enchanted_creatures_damage_back_onto_itself() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), earth_elemental()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[guilty_conscience(), guilty_conscience()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let plains_ids = all_on_battlefield(&engine, p0, plains());

    // Enchant 4/5 Earth Elemental and 2/2 opponent Grizzly Bears.
    tap_mana_where(&mut engine, p0, |id| id == plains_ids[0]);
    cast_with_floating(&mut engine, p0, guilty_conscience());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elemental],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    tap_mana_where(&mut engine, p0, |id| id == plains_ids[1]);
    cast_with_floating(&mut engine, p0, guilty_conscience());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // 4/5 Earth Elemental deals 4 combat damage to P1 -> takes 4 from Conscience and survives.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elemental, Defender::Player(p1))],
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
    assert_eq!(life_of(&engine, p1), 16);
    assert!(on_battlefield(&engine, p0, earth_elemental()).is_some());

    // Opponent's 2/2 Grizzly Bears attacks P0 -> deals 2, Conscience deals 2 back and kills Bears.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p0), 18);
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
}
