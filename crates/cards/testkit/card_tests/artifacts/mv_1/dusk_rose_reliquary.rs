//! Dusk Rose Reliquary: a creature given up, a creature locked away.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("dca7102e-c020-4fdc-9b59-f186e3e615a5")
}

/// "As an additional cost to cast this spell, sacrifice an artifact or
/// creature." and "When this artifact enters, exile target artifact or
/// creature an opponent controls until this artifact leaves the battlefield."
#[test]
fn the_angel_is_gone_as_long_as_the_reliquary_stays() {
    let (bears, angel) = (index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    let hand = [card(), index::DISENCHANT];
    let mut e = kit::game_now(SEED, &[bears], &[angel], &hand, &[]);
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, angel));
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[mine, theirs]);
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Exile);

    let reliquary = kit::obj(&e, P0, card());
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    kit::cast_at(&mut e, P0, index::DISENCHANT, &[reliquary], &[]);
    assert_eq!(kit::zone_of(&e, reliquary), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Battlefield);
}

/// With nothing to sacrifice it can't be cast.
#[test]
fn without_a_sacrifice_there_is_no_reliquary() {
    let mut e = kit::game_now(SEED, &[], &[index::SERRA_ANGEL], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    assert!(!kit::castable(&e, P0, card()));
}
