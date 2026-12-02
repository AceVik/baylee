//! `crates/cards/sets/2006/src/dis/sandstorm_eidolon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn sandstorm_eidolon() -> CardIndex {
    card_index("84fe1c59-3f7b-4c1c-9bc4-78a185cfcc0c")
}

/// Sandstorm Eidolon ({3}{R} 2/2 Spirit):
/// "{R}, Sacrifice this creature: Target creature can't block this turn."
/// "Whenever you cast a multicolored spell, you may return this card from your
/// graveyard to your hand."
#[test]
fn sandstorm_eidolon_stops_blocker_and_recurs_on_multicolored_spell() {
    let mut e = lk::game(
        SEED,
        &[sandstorm_eidolon(), index::HILL_GIANT],
        &[index::GRIZZLY_BEARS],
        &[index::REACH_THROUGH_MISTS, index::LIGHTNING_HELIX],
        &[],
    );
    let eidolon = lk::obj(&e, lk::P0, sandstorm_eidolon());
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Ability 0: {R}, Sacrifice -> target Grizzly Bears can't block this turn.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::use_ability(&mut e, lk::P0, sandstorm_eidolon(), 0, &[bears], &[]);
    assert_eq!(lk::zone_of(&e, eidolon), Zone::Graveyard);

    let offer = lk::attack(&mut e, &[giant]);
    assert!(!lk::may_block(&offer, bears, giant));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    // Monocolored spell (Reach Through Mists) does NOT trigger graveyard recursion.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, lk::P0, index::REACH_THROUGH_MISTS, &[], &[]);
    assert_eq!(lk::zone_of(&e, eidolon), Zone::Graveyard);

    // Multicolored spell (Lightning Helix) triggers graveyard MayDo -> returns to hand.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::White, 1)],
    );
    lk::announce(&mut e, lk::P0, index::LIGHTNING_HELIX, 0, 0, &[], &[lk::P1]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, eidolon), Zone::Hand);
    assert_eq!(lk::life(&e, lk::P1), 14);
}
