//! `creatures/enchantments/mv_6/goldenhide_ox.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn goldenhide_ox() -> CardIndex {
    card_index("2934233a-b90c-45df-b604-ce462480bbb7")
}

/// "Constellation — Whenever this creature or another enchantment you control
/// enters, target creature must be blocked this turn if able.": the Ox itself
/// and Glorious Anthem trigger it, the opponent's enchantment does not.
#[test]
fn goldenhide_ox_forces_a_block_for_each_enchantment_of_yours() {
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::WALL_OF_STONE, index::WALL_OF_WOOD],
        &[goldenhide_ox(), index::GLORIOUS_ANTHEM],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let stone = lk::obj(&e, P1, index::WALL_OF_STONE);
    let wood = lk::obj(&e, P1, index::WALL_OF_WOOD);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 5)],
    );
    cast_with_floating(&mut e, P0, goldenhide_ox());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P0, index::GLORIOUS_ANTHEM);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);

    lk::attack(&mut e, &[bears, giant]);
    assert!(
        e.apply(
            P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(stone, bears)]
            }
        )
        .is_err(),
        "each of the two targets must be blocked"
    );
    lk::block(&mut e, &[(stone, bears), (wood, giant)]);
}

/// An enchantment of the opponent's entering is none of "you control".
#[test]
fn goldenhide_ox_ignores_the_opponents_enchantment() {
    let mut e = lk::game_now(
        SEED,
        &[goldenhide_ox()],
        &[],
        &[],
        &[index::GLORIOUS_ANTHEM],
    );
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
    });
    lk::float(
        &mut e,
        P1,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 1)],
    );
    lk::cast_at(&mut e, P1, index::GLORIOUS_ANTHEM, &[], &[]);
    assert!(on_battlefield(&e, P1, index::GLORIOUS_ANTHEM).is_some());
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "no target was asked for"
    );
}
