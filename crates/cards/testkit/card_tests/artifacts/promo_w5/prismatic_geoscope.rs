//! `cards/artifacts/.../prismatic_geoscope.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn prismatic_geoscope() -> CardIndex {
    card_index("be838f57-4e74-44ad-aee1-506e63b0ff37")
}

/// Enters tapped, and `{T}` adds X mana in any combination of colors equal to
/// the number of basic land types among lands you control.
#[test]
fn prismatic_geoscope_enters_tapped_and_produces_domain_mana_combination() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), island(), badlands(), forest(), plains()])
        .battlefield(1, &[swamp(), island()])
        .hand(0, &[prismatic_geoscope()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, prismatic_geoscope());
    pass_until(&mut engine, stack_is_empty);

    let geoscope = on_battlefield(&engine, p0, prismatic_geoscope()).expect("Geoscope on board");
    assert!(is_tapped(&engine, geoscope));

    // Next p0 turn: all 5 basic land types (Plains, Island, Swamp+Mountain via Badlands, Forest).
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    activate(&mut engine, p0, prismatic_geoscope(), 0);
    for color in [
        ManaColor::White,
        ManaColor::Blue,
        ManaColor::Black,
        ManaColor::Red,
        ManaColor::Green,
    ] {
        engine.apply(p0, PlayerAction::ChooseColor(color)).unwrap();
    }

    assert!(is_tapped(&engine, geoscope));
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::White),
        1
    );
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Blue),
        1
    );
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Black),
        1
    );
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        1
    );
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
}
