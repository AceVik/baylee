//! `crates/cards/sets/2004/src/chk/kumano_s_pupils.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kumano_s_pupils() -> CardIndex {
    card_index("f7f8a186-313e-4a29-bf4e-b6a200dfd1ed")
}

/// Kumano's Pupils ({4}{R} 3/3 Human Shaman):
/// "If a creature dealt damage by this creature this turn would die, exile it
/// instead."
#[test]
fn kumano_s_pupils_exiles_creature_it_damaged_in_combat_only() {
    let mut e = lk::game(
        SEED,
        &[kumano_s_pupils()],
        &[index::HILL_GIANT, index::GRIZZLY_BEARS],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let pupils = lk::obj(&e, lk::P0, kumano_s_pupils());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // 3/3 Pupils trades in combat with 3/3 Hill Giant -> Hill Giant is exiled, Pupils dies to GY.
    let offer = lk::attack(&mut e, &[pupils]);
    assert!(lk::may_block(&offer, giant, pupils));
    lk::block(&mut e, &[(giant, pupils)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, giant), Zone::Exile);
    assert_eq!(lk::zone_of(&e, pupils), Zone::Graveyard);

    // Control: undamaged Grizzly Bears killed by Lightning Bolt goes to graveyard.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
}
