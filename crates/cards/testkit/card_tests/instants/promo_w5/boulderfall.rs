//! `sets/2013/src/ths/boulderfall.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::choice::NumberPrompt;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn boulderfall() -> CardIndex {
    card_index("2160aed4-5a7a-4eca-96b5-707204fa73bb")
}

/// Boulderfall (`2160aed4-5a7a-4eca-96b5-707204fa73bb`) — {6}{R}{R} Instant:
/// "Boulderfall deals 5 damage divided as you choose among any number of targets."
#[test]
fn boulderfall_divides_five_damage_among_creatures_and_player() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::WALL_OF_STONE],
        &[boulderfall()],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let wall = lk::obj(&e, P1, index::WALL_OF_STONE);

    lk::float(&mut e, P0, &[(ManaColor::Red, 8)]);
    cast_with_floating(&mut e, P0, boulderfall());
    lk::aim(&mut e, &[bears, wall], &[P1]);

    // Split 5 damage as 2 to Bears, 2 to Wall of Stone, remainder 1 to P1.
    for share in [2_u32, 2_u32] {
        assert!(matches!(
            e.pending(),
            Pending::ChooseNumber {
                reason: NumberPrompt::DivideDamage { .. },
                ..
            }
        ));
        e.apply(P0, PlayerAction::ChooseNumber(share)).unwrap();
    }
    lk::settle(&mut e);

    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Graveyard,
        "2 damage kills 2/2 Bears"
    );
    assert_eq!(lk::damage_on(&e, wall), 2, "2 damage marked on 0/8 Wall");
    assert_eq!(lk::life(&e, P1), 19, "remaining 1 damage hits P1");
}
