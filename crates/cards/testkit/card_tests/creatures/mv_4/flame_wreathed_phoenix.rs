//! `cards/creatures/mv_4/flame_wreathed_phoenix.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn phoenix() -> CardIndex {
    card_index("24b9204f-ecc8-472e-9296-f999adf1ab1b")
}

/// Casts it; the opponent answers the tribute.
fn cast(revision: u16, paid: bool) -> (Engine<RegistryLookup>, ObjectId) {
    let bolts = [phoenix(), index::LIGHTNING_BOLT, index::LIGHTNING_BOLT];
    let mut e = lk::game_at(revision, SEED, &[], &[], &bolts, &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
    lk::cast_until_asked(&mut e, lk::P0, phoenix());
    lk::may(&mut e, lk::P1, paid);
    lk::settle(&mut e);
    let bird = lk::obj(&e, lk::P0, phoenix());
    (e, bird)
}

fn has(e: &Engine<RegistryLookup>, id: ObjectId, keyword: KeywordSet) -> bool {
    let now = e.state().object(id).expect("on the battlefield");
    now.characteristics().keywords.contains(keyword)
}

fn size(e: &Engine<RegistryLookup>, id: ObjectId) -> (Option<i16>, Option<i16>) {
    let now = e.state().object(id).expect("on the battlefield");
    (now.characteristics().power, now.characteristics().toughness)
}

/// "When this creature enters, if tribute wasn't paid, it gains haste and "When
/// this creature dies, return it to its owner's hand.""
///
/// `COMPAT(rules_revision 8)`: below it what it gained was gone before its death
/// was seen, and it stayed in the graveyard.
#[test]
fn flame_wreathed_phoenix_returns_where_no_tribute_was_paid() {
    for (revision, home) in [(7, Zone::Graveyard), (RULES_REVISION, Zone::Hand)] {
        let (mut e, bird) = cast(revision, false);
        assert_eq!(size(&e, bird), (Some(3), Some(3)));
        assert!(has(&e, bird, KeywordSet::FLYING) && has(&e, bird, KeywordSet::HASTE));
        lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bird], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bird), home, "revision {revision}");
    }
}

/// With the two counters it is a 5/5 flyer that gained nothing.
#[test]
fn flame_wreathed_phoenix_stays_dead_where_tribute_was_paid() {
    let (mut e, bird) = cast(RULES_REVISION, true);
    assert_eq!(size(&e, bird), (Some(5), Some(5)));
    assert!(has(&e, bird, KeywordSet::FLYING) && !has(&e, bird, KeywordSet::HASTE));
    for _ in 0..2 {
        assert_eq!(lk::zone_of(&e, bird), Zone::Battlefield);
        lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bird], &[]);
        lk::settle(&mut e);
    }
    assert_eq!(lk::zone_of(&e, bird), Zone::Graveyard);
}
