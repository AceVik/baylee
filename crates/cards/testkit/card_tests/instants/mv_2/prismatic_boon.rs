//! Prismatic Boon: one color, X creatures.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("aee5dda1-2181-40d5-9846-85d154e1d5da")
}

/// "Choose a color. X target creatures gain protection from the chosen color until end of turn."
#[test]
fn every_target_is_protected_from_the_chosen_color() {
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(
        SEED,
        &[bears, gray_ogre(), llanowar_elves()],
        &[],
        &[card(), bolt],
        &[],
    );
    let (bear, ogre) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, gray_ogre()));
    let elves = kit::obj(&e, P0, llanowar_elves());
    kit::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Blue, 3)]);
    kit::announce(&mut e, P0, card(), 0, 2, &[bear, ogre], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    kit::settle(&mut e);

    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, bolt);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("the bolt asks for a target, got {:?}", e.pending());
    };
    assert!(options.contains(&elves));
    assert!(!options.contains(&bear) && !options.contains(&ogre));
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
