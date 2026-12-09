//! `sets/2013/src/dgm/riot_control.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn riot_control() -> CardIndex {
    card_index("a189e20f-1072-4608-9e50-da2a9d7a7ee3")
}

/// Riot Control (`a189e20f-1072-4608-9e50-da2a9d7a7ee3`) — {2}{W} Instant:
/// "You gain 1 life for each creature your opponents control. Prevent all damage that would be
/// dealt to you this turn."
#[test]
fn riot_control_gains_life_per_opposing_creature_and_prevents_all_damage_to_you() {
    let mut e = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES],
        &[
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::SAVANNAH_LIONS,
        ],
        &[riot_control()],
        &[index::LIGHTNING_BOLT],
    );
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    reach_their_main_phase(&mut e, P1);
    lk::attack(&mut e, &[giant]);
    lk::block(&mut e, &[]);
    lk::pass_once(&mut e);

    lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
    lk::cast_at(&mut e, P0, riot_control(), &[], &[]);
    assert_eq!(
        lk::life(&e, P0),
        23,
        "gained 1 life for each of P1's 3 creatures"
    );

    // Combat damage from unblocked Hill Giant is prevented.
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, P0), 23, "combat damage prevented");

    // Noncombat damage from Lightning Bolt is also prevented this turn.
    lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P1, index::LIGHTNING_BOLT, &[], &[P0]);
    assert_eq!(lk::life(&e, P0), 23, "noncombat damage also prevented");
}
