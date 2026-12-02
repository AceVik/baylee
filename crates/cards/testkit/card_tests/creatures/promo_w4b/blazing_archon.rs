//! `crates/cards/sets/2005/src/rav/blazing_archon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn blazing_archon() -> CardIndex {
    card_index("82a70e4c-01ed-4280-80e4-86cb2bf6e63d")
}

/// Blazing Archon ({6}{W}{W}{W} 5/6 Archon):
/// "Flying. Creatures can't attack you."
#[test]
fn blazing_archon_stops_creatures_attacking_you_but_not_other_players() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let p2 = PlayerId::new(2);
    let mut e = Duel::table(SEED, plains(), 3)
        .battlefield(0, &[blazing_archon()])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    let archon = lk::obj(&e, p0, blazing_archon());
    let bears = lk::obj(&e, p1, index::GRIZZLY_BEARS);
    assert!(keywords(&e, archon).contains(KeywordSet::FLYING));

    // Advance to P1's declare-attackers step: Bears cannot attack P0, but CAN attack P2.
    reach_their_main_phase(&mut e, p1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    assert!(
        e.apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0))],
            },
        )
        .is_err(),
        "Blazing Archon prevents creatures from attacking P0"
    );
    e.apply(
        p1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bears, Defender::Player(p2))],
        },
    )
    .expect("P1's Bears can still attack P2");
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, p0), 20);
    assert_eq!(lk::life(&e, p2), 18);
}
