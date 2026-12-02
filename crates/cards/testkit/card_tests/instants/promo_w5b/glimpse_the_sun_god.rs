//! `Glimpse the Sun God` — `{X}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn glimpse_the_sun_god() -> CardIndex {
    card_index("87cc3a67-b4f0-41f0-9e34-745ef23aa479")
}

/// Oracle: "Tap X target creatures. Scry 1."
#[test]
fn glimpse_the_sun_god_taps_x_creatures_and_scries_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[glimpse_the_sun_god()])
        .battlefield(0, &[plains(), plains(), plains()])
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::ELITE_VANGUARD,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let top = *partials_w1b_kit::library_of(&engine, p0).last().unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let vanguard = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, glimpse_the_sun_god());
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, giant],
                players: vec![],
            },
        )
        .unwrap();

    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::Arrange { cards, piles, .. } => {
            assert_eq!(*piles, scry_piles(1));
            Some(look_answer(cards, &[top]))
        }
        _ => None,
    });

    assert!(is_tapped(&engine, bears));
    assert!(is_tapped(&engine, giant));
    assert!(!is_tapped(&engine, vanguard));
    assert_eq!(
        partials_w1b_kit::library_of(&engine, p0).first().copied(),
        Some(top)
    );
}
