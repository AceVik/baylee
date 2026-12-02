//! `cards/instants/mv_1/vault_skyward.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "e2a32a0f-bf06-4cb3-a704-ff0f783f19e4"
fn vault_skyward() -> CardIndex {
    card_index("e2a32a0f-bf06-4cb3-a704-ff0f783f19e4")
}

/// Vault Skyward (`{U}`): grants target creature flying until end of turn and
/// untaps it, losing flying after cleanup.
#[test]
fn vault_skyward_grants_flying_uot_and_untaps_target_creature() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[vault_skyward()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    // Attack with Grizzly Bears so it becomes tapped.
    let _ = lk::attack(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert!(lk::tapped(&engine, bears));
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, vault_skyward(), &[bears], &[]);

    assert!(!lk::tapped(&engine, bears), "Vault Skyward untapped Bears");
    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut engine, P1);
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));
}
