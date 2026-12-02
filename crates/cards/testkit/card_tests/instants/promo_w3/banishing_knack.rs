//! `cards/instants/mv_1/banishing_knack.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "6f23621e-eceb-402e-a8d3-8e2b734762b3"
fn banishing_knack() -> CardIndex {
    card_index("6f23621e-eceb-402e-a8d3-8e2b734762b3")
}

/// Banishing Knack (`{U}`): grants target creature `{T}: Return target nonland
/// permanent to its owner's hand` until end of turn, excluding lands and
/// expiring after cleanup.
#[test]
fn banishing_knack_grants_nonland_bounce_ability_until_end_of_turn() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::SOL_RING, index::FOREST],
        &[banishing_knack()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let ring = lk::obj(&engine, P1, index::SOL_RING);
    let p1_forest = lk::obj(&engine, P1, index::FOREST);

    // Cast Banishing Knack on Grizzly Bears.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, banishing_knack(), &[bears], &[]);

    // Find the newly granted activated ability on Grizzly Bears.
    let granted_idx = match engine.pending() {
        Pending::Priority { legal, .. } => legal
            .abilities
            .iter()
            .find_map(|&(id, idx)| (id == bears).then_some(idx))
            .expect("Grizzly Bears gained the tap-to-bounce ability"),
        other => panic!("expected priority after Banishing Knack, got {other:?}"),
    };

    engine
        .apply(
            P0,
            PlayerAction::ActivateAbility {
                source: bears,
                ability_index: granted_idx,
            },
        )
        .expect("activate granted bounce ability");

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected target choice for bounce, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&ring), "nonland Sol Ring is legal");
    assert!(
        !options.contains(&p1_forest),
        "land Forest must not be a legal target"
    );
    lk::aim(&mut engine, &[ring], &[]);
    lk::settle(&mut engine);

    assert!(lk::tapped(&engine, bears), "Bears tapped as cost");
    assert_eq!(lk::zone_of(&engine, ring), Zone::Hand);

    // Granted ability wears off by P0's next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected priority next turn, got {:?}", engine.pending());
    };
    assert!(
        !legal.abilities.iter().any(|&(id, _)| id == bears),
        "granted ability expires at end of turn"
    );
}
