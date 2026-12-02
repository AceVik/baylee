//! `cards/2005/src/rav/quickchange.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "77f34281-6f93-4043-a13d-8d83014e7620"
fn quickchange() -> CardIndex {
    card_index("77f34281-6f93-4043-a13d-8d83014e7620")
}

/// Quickchange ({1}{U}): changes target creature to any chosen combination of
/// colors until end of turn, draws a card, and reverts at cleanup.
#[test]
fn quickchange_sets_chosen_colors_until_eot_and_draws() {
    let mut engine = lk::game(SEED, &[index::GRIZZLY_BEARS], &[], &[quickchange()], &[]);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let hand_before = hand_count(&engine, P0);

    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .characteristics()
            .colors,
        ColorSet::from_slice(&[Color::Green])
    );

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, quickchange());
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });

    let wanted = ColorSet::from_slice(&[Color::Blue, Color::Red]);
    let Pending::ChooseCastMode {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, P0);
    assert_eq!(
        options.len(),
        31,
        "all 31 non-empty subsets of the 5 colors"
    );
    let slot = options
        .iter()
        .find(|o| o.kind == CastModeKind::Colors(wanted))
        .expect("Blue+Red combination offered");
    let idx = usize::try_from(slot.index).expect("mode index");
    engine.apply(P0, PlayerAction::ChooseMode(idx)).unwrap();
    lk::settle(&mut engine);

    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .characteristics()
            .colors,
        wanted,
        "Grizzly Bears became Blue and Red (no longer Green)"
    );
    assert_eq!(
        hand_count(&engine, P0),
        hand_before,
        "spent Quickchange (-1) and drew 1 card (+1)"
    );

    // Color change expires at end of turn.
    reach_their_main_phase(&mut engine, P1);
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .characteristics()
            .colors,
        ColorSet::from_slice(&[Color::Green])
    );
}
