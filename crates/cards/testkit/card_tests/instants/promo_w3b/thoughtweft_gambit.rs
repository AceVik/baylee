//! `Thoughtweft Gambit` — `{4}{W/U}{W/U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn thoughtweft_gambit() -> CardIndex {
    card_index("ddf8d3d2-b0f9-43bc-9c9e-cb08fdedcc72")
}

/// Oracle: "Tap all creatures your opponents control and untap all creatures
/// you control."
#[test]
fn thoughtweft_gambit_taps_opponents_creatures_and_untaps_yours() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[thoughtweft_gambit()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT, index::SAVANNAH_LIONS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();

    // Attack with ONLY Grizzly Bears so P0 controls 1 tapped and 1 untapped creature,
    // while P1 controls 2 untapped creatures.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert!(is_tapped(&engine, bears));
    assert!(!is_tapped(&engine, vanguard));
    assert!(!is_tapped(&engine, giant));
    assert!(!is_tapped(&engine, lions));

    cast_from_hand(&mut engine, p0, thoughtweft_gambit());
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, bears), "your tapped creature untapped");
    assert!(
        !is_tapped(&engine, vanguard),
        "your untapped creature stayed untapped"
    );
    assert!(is_tapped(&engine, giant), "opponent's Hill Giant tapped");
    assert!(
        is_tapped(&engine, lions),
        "opponent's Savannah Lions tapped"
    );
}
