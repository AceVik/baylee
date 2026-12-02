//! `crates/cards/sets/2006/src/dis/stoic_ephemera.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn stoic_ephemera() -> CardIndex {
    card_index("eee83439-2dee-47d7-97f8-d75bef70c40e")
}

/// Stoic Ephemera ({2}{W} 5/5 Spirit):
/// "Defender, flying."
/// "When this creature blocks, sacrifice it at end of combat."
#[test]
fn stoic_ephemera_defends_flies_and_sacrifices_at_end_of_combat_after_blocking() {
    let mut e = lk::game(SEED, &[stoic_ephemera()], &[index::WIND_DRAKE], &[], &[]);
    let ephemera = lk::obj(&e, lk::P0, stoic_ephemera());
    let drake = lk::obj(&e, lk::P1, index::WIND_DRAKE);

    assert!(keywords(&e, ephemera).contains(KeywordSet::DEFENDER));
    assert!(keywords(&e, ephemera).contains(KeywordSet::FLYING));
    assert!(!lk::attackers_offered(&mut e).contains(&ephemera));

    // On P1's turn, Stoic Ephemera blocks flying 2/2 Wind Drake, kills it, then sacrifices at EoC.
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[drake]);
    assert!(lk::may_block(&offer, ephemera, drake));
    lk::block(&mut e, &[(ephemera, drake)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, drake), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, ephemera),
        Zone::Graveyard,
        "sacrificed at end of combat after blocking"
    );
}
