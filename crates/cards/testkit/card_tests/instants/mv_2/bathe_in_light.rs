//! Bathe in Light: the target and every creature sharing a color with it are
//! protected.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8e862a8e-7954-43ad-9bc0-09ce7b9859f0")
}

/// "Choose a color. Target creature and each other creature that shares a
/// color with it gain protection from the chosen color until end of turn."
#[test]
fn creatures_sharing_a_color_with_the_target_are_protected() {
    let (bears, spider) = (index::GRIZZLY_BEARS, index::GIANT_SPIDER);
    let (giant, myr, bolt) = (
        index::HILL_GIANT,
        index::DARKSTEEL_MYR,
        index::LIGHTNING_BOLT,
    );
    let mut e = kit::game_now(SEED, &[bears, giant, myr], &[spider], &[card(), bolt], &[]);
    let target = kit::obj(&e, P0, bears);
    let kin = kit::obj(&e, P1, spider);
    let others = [kit::obj(&e, P0, giant), kit::obj(&e, P0, myr)];
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[target], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    kit::settle(&mut e);

    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, bolt);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("Lightning Bolt wants a target: {:?}", e.pending());
    };
    assert!(
        !options.contains(&target) && !options.contains(&kin),
        "{options:?}"
    );
    assert!(others.iter().all(|id| options.contains(id)), "{options:?}");
}

/// A colorless creature shares no color, not even with another one.
#[test]
fn a_colorless_target_is_protected_alone() {
    let (myr, thopter, bolt) = (
        index::DARKSTEEL_MYR,
        index::ORNITHOPTER,
        index::LIGHTNING_BOLT,
    );
    let mut e = kit::game_now(SEED, &[myr, thopter], &[], &[card(), bolt], &[]);
    let (target, other) = (kit::obj(&e, P0, myr), kit::obj(&e, P0, thopter));
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[target], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    kit::settle(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, bolt);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("Lightning Bolt wants a target: {:?}", e.pending());
    };
    assert!(
        !options.contains(&target) && options.contains(&other),
        "{options:?}"
    );
}
