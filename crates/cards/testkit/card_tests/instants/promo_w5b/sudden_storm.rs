//! `Sudden Storm` — `{3}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sudden_storm() -> CardIndex {
    card_index("32e915fb-3836-4bed-93b1-61c9c3951ad1")
}

/// Oracle: "Tap up to two target creatures. Those creatures don't untap during their controllers' next untap steps. Scry 1."
#[test]
fn sudden_storm_taps_up_to_two_suppresses_next_untap_and_scries_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[sudden_storm()])
        .battlefield(0, &[island(), island(), island(), island()])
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

    cast_from_hand(&mut engine, p0, sudden_storm());
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 2));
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

    assert!(is_tapped(&engine, bears) && is_tapped(&engine, giant));
    assert!(!is_tapped(&engine, vanguard));
    assert_eq!(
        partials_w1b_kit::library_of(&engine, p0).first().copied(),
        Some(top)
    );

    reach_their_main_phase(&mut engine, p1);
    assert!(is_tapped(&engine, bears) && is_tapped(&engine, giant));

    reach_their_main_phase(&mut engine, p1);
    assert!(!is_tapped(&engine, bears) && !is_tapped(&engine, giant));
}
