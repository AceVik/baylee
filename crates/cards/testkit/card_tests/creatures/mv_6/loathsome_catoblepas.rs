//! `creatures/mv_6/loathsome_catoblepas.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn loathsome_catoblepas() -> CardIndex {
    card_index("c6f68e4b-af2b-43d5-8052-104defe7f3ec")
}

/// "{2}{G}: This creature must be blocked this turn if able."
#[test]
fn loathsome_catoblepas_forces_a_block_of_itself() {
    let mut e = lk::game_now(
        SEED,
        &[loathsome_catoblepas(), index::HILL_GIANT],
        &[index::WALL_OF_STONE],
        &[],
        &[],
    );
    let beast = lk::obj(&e, P0, loathsome_catoblepas());
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let wall = lk::obj(&e, P1, index::WALL_OF_STONE);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    lk::use_ability(&mut e, P0, loathsome_catoblepas(), 0, &[], &[]);
    lk::must_be_blocked(&mut e, beast, giant, wall);
}

/// "When this creature dies, target creature an opponent controls gets -3/-3
/// until end of turn."
#[test]
fn loathsome_catoblepas_dying_shrinks_an_opponents_creature() {
    let mut e = lk::game_now(
        SEED,
        &[loathsome_catoblepas(), index::GRIZZLY_BEARS],
        &[index::HILL_GIANT, index::WALL_OF_STONE],
        &[index::HERO_S_DOWNFALL],
        &[],
    );
    let beast = lk::obj(&e, P0, loathsome_catoblepas());
    let theirs = [
        lk::obj(&e, P1, index::HILL_GIANT),
        lk::obj(&e, P1, index::WALL_OF_STONE),
    ];
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P0, index::HERO_S_DOWNFALL);
    lk::aim(&mut e, &[beast], &[]);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);
    let Pending::ChooseTargets { mut options, .. } = e.pending().clone() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    options.sort_unstable();
    let mut able = theirs.to_vec();
    able.sort_unstable();
    assert_eq!(options, able, "\"a creature an opponent controls\"");
    lk::aim(&mut e, &[theirs[1]], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, theirs[1]), (-3, 5));
    assert_eq!(pt(&e, theirs[0]), (3, 3));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(pt(&e, theirs[1]), (0, 8), "until end of turn");
}
