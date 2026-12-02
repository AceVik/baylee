//! `cards/2005/src/rav/pollenbright_wings.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pollenbright_wings() -> CardIndex {
    card_index("582c8030-1d41-4c63-8ed6-06aad398a96c")
}

/// `Pollenbright Wings` ({4}{G}{W}, Enchantment — Aura):
/// Grants flying and creates Saproling tokens equal to combat damage dealt by
/// enchanted creature to a player (only when dealing combat damage to a player).
#[test]
fn pollenbright_wings_grants_flying_and_makes_saprolings_on_player_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                plains(),
                earth_elemental(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[pollenbright_wings()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    cast_from_hand(&mut engine, p0, pollenbright_wings());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elemental],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, elemental).contains(KeywordSet::FLYING));

    // P1's non-flying Grizzly Bears cannot block; Earth Elemental deals 4 combat dmg -> 4 1/1 green Saprolings.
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
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(bears, elemental)],
                },
            )
            .is_err()
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(life_of(&engine, p1), 16);
    let saprolings = tokens_of(&engine, p0);
    assert_eq!(saprolings.len(), 4);
    assert_eq!(pt(&engine, saprolings[0]), (1, 1));
    assert!(
        engine
            .state()
            .object(saprolings[0])
            .unwrap()
            .characteristics()
            .colors
            .contains(Color::Green)
    );
}
