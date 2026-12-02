//! `cards/artifacts/.../corrupted_grafstone.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn corrupted_grafstone() -> CardIndex {
    card_index("4c702b96-3288-435d-9154-5b7454419896")
}

/// Enters tapped and produces one mana of any color shared with a card in
/// your graveyard (ignoring opponent's graveyard).
#[test]
fn corrupted_grafstone_enters_tapped_and_produces_colors_in_your_graveyard() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains()])
        .hand(
            0,
            &[corrupted_grafstone(), lightning_bolt(), giant_growth()],
        )
        .hand(1, &[unsummon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, corrupted_grafstone());
    pass_until(&mut engine, stack_is_empty);

    let grafstone = on_battlefield(&engine, p0, corrupted_grafstone()).expect("Grafstone on board");
    assert!(is_tapped(&engine, grafstone));

    let _ = hand_to_graveyard(&mut engine, p0, lightning_bolt());
    let _ = hand_to_graveyard(&mut engine, p0, giant_growth());
    let _ = hand_to_graveyard(&mut engine, p1, unsummon());

    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    activate(&mut engine, p0, corrupted_grafstone(), 0);
    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!(
            "expected Grafstone color choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(options.len(), 2);
    assert!(options.contains(&ManaColor::Red));
    assert!(options.contains(&ManaColor::Green));
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
}
