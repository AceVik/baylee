//! `cards/instants/mv_2/altar_s_reap.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "6a125750-2b8c-4f9d-8173-ac8d14c91ddb"
fn altar_s_reap() -> CardIndex {
    card_index("6a125750-2b8c-4f9d-8173-ac8d14c91ddb")
}

/// Altar's Reap (`{1}{B}`): uncastable without a creature you control to
/// sacrifice; sacrificing a controlled creature draws two cards.
#[test]
fn altar_s_reap_sacrifices_your_creature_and_draws_two() {
    let mut engine = lk::game(
        SEED,
        &[index::SOL_RING],
        &[index::GRIZZLY_BEARS],
        &[altar_s_reap(), index::SAVANNAH_LIONS],
        &[],
    );
    let opp_bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let my_ring = lk::obj(&engine, P0, index::SOL_RING);

    // Without a creature P0 controls, Altar's Reap cannot be cast.
    lk::float(&mut engine, P0, &[(ManaColor::Black, 2)]);
    assert!(
        !lk::castable(&engine, P0, altar_s_reap()),
        "requires a creature you control to sacrifice"
    );

    // Deploy Savannah Lions, then cast Altar's Reap sacrificing it.
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, index::SAVANNAH_LIONS);
    lk::settle(&mut engine);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let lib_before = library_size(&engine, P0);

    cast_with_floating(&mut engine, P0, altar_s_reap());
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        assert_eq!(options, vec![lions]);
        assert!(!options.contains(&my_ring));
        assert!(!options.contains(&opp_bears));
        engine
            .apply(
                P0,
                PlayerAction::ChooseObjects {
                    objects: vec![lions],
                },
            )
            .unwrap();
    }
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, lions), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, opp_bears), Zone::Battlefield);
    assert_eq!(library_size(&engine, P0), lib_before - 2, "drew 2 cards");
}
