//! `cards/creatures/promo_w6f/prismwake_merrow.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};

fn prismwake_merrow() -> CardIndex {
    card_index("7d5126a9-ab81-4de6-817d-3b4b84c7ca5f")
}

/// Prismwake Merrow ({2}{U} 2/1 Merfolk Wizard):
/// "Flash"
/// "When this creature enters, target permanent becomes the color or colors
/// of your choice until end of turn."
#[test]
fn prismwake_merrow_flashes_in_on_opponents_turn_and_recolors_target_until_eot() {
    let mut e = lk::game(SEED, &[], &[grizzly_bears()], &[prismwake_merrow()], &[]);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(
        e.state().object(opp_bear).unwrap().characteristics().colors,
        ColorSet::of(Color::Green)
    );

    // Flash lets you cast it on the opponent's turn when you receive priority.
    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Blue, 1)],
    );
    assert!(lk::castable(&e, lk::P0, prismwake_merrow()));
    cast_with_floating(&mut e, lk::P0, prismwake_merrow());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_bear], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });

    let wanted = ColorSet::of(Color::Red).union(ColorSet::of(Color::Black));
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P0);
    let idx = options
        .iter()
        .find(|o| o.kind == CastModeKind::Colors(wanted))
        .expect("Red+Black combination offered")
        .index;
    e.apply(
        player,
        PlayerAction::ChooseMode(usize::try_from(idx).unwrap()),
    )
    .unwrap();
    lk::settle(&mut e);

    let merrow = lk::obj(&e, lk::P0, prismwake_merrow());
    assert_eq!(pt(&e, merrow), (2, 1));
    assert!(keywords(&e, merrow).contains(KeywordSet::FLASH));
    assert_eq!(
        e.state().object(opp_bear).unwrap().characteristics().colors,
        wanted,
        "becomes the chosen colors, overwriting green"
    );

    // Color change wears off on the next turn.
    assert!(walk_to_own_main(&mut e, lk::P0));
    assert_eq!(
        e.state().object(opp_bear).unwrap().characteristics().colors,
        ColorSet::of(Color::Green)
    );
}
