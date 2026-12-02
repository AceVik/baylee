//! `cards/2001/src/pls/planeswalker_s_fury.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn planeswalker_s_fury() -> CardIndex {
    card_index("2e482522-2eef-4f6c-887a-fcc51be61dc2")
}

/// `Planeswalker's Fury` ({2}{R}, Enchantment):
/// `{3}{R}`, only as a sorcery: target opponent reveals a card at random from
/// hand and takes damage equal to its mana value.
#[test]
fn planeswalker_s_fury_deals_revealed_mana_value_as_sorcery_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                planeswalker_s_fury(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let fury = on_battlefield(&engine, p0, planeswalker_s_fury()).unwrap();

    // Activate during P0's main phase targeting P1 holding MV 5 Earth Elemental -> 5 dmg.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, planeswalker_s_fury(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 15);

    // Advance to P1's main phase after Fury was activated -> cannot activate on opponent's turn.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal, .. } = engine.pending() else {
        unreachable!()
    };
    assert_eq!(*player, p0);
    assert!(
        !legal.abilities.contains(&(fury, 0)),
        "sorcery-speed ability cannot activate on opponent's turn"
    );
}
