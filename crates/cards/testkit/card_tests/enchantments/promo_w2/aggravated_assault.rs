//! `cards/2002/src/ons/aggravated_assault.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn aggravated_assault() -> CardIndex {
    card_index("20129459-a386-41eb-899d-1aede3427300")
}

/// `Aggravated Assault` ({2}{R}, Enchantment):
/// `{3}{R}{R}` as a sorcery untaps all creatures you control and creates an
/// additional combat phase followed by an additional main phase.
#[test]
fn aggravated_assault_untaps_your_creatures_and_adds_combat_then_main() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                aggravated_assault(),
                gray_ogre(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let assault = on_battlefield(&engine, p0, aggravated_assault()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();

    // First combat: attack with Gray Ogre (tapped), P1 drops to 18.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(ogre, Defender::Player(p1))],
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
    assert!(is_tapped(&engine, ogre));
    assert_eq!(life_of(&engine, p1), 18);

    // Sorcery-speed restriction check on P1's turn after activating now: first activate in SecondMain.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, aggravated_assault(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, ogre), "Assault untapped your creatures");

    // Additional combat phase follows SecondMain -> attack again -> P1 drops to 16.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(ogre, Defender::Player(p1))],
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

    // On P1's turn, P0 cannot activate Aggravated Assault.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal, .. } = engine.pending() else {
        unreachable!()
    };
    assert_eq!(*player, p0);
    assert!(!legal.abilities.contains(&(assault, 0)));
}
