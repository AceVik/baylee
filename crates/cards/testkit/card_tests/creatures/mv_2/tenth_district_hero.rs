//! Tenth District Hero: a detective first, a legend only then.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("0953772c-9374-4616-9c04-5838aaf626c9")
}

/// Uses this ability and exiles these cards as evidence.
#[track_caller]
fn investigate(e: &mut Engine<RegistryLookup>, ability: u32, evidence: &[ObjectId]) {
    kit::float(e, P0, &[(ManaColor::White, 1), (ManaColor::Colorless, 2)]);
    activate(e, P0, card(), ability);
    kit::resolve_with(e, evidence);
}

/// "This creature becomes a Human Detective with base power and toughness 4/4
/// and gains vigilance." and "If this creature is a Detective, it becomes a
/// legendary creature named Mileva, the Stalwart, it has base power and
/// toughness 5/5, and it gains 'Other creatures you control have
/// indestructible.'"
#[test]
fn the_second_step_needs_the_first() {
    let (angel, bears) = (index::SERRA_ANGEL, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[angel, angel, angel], &[]);
    let (hero, other) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    let evidence: Vec<ObjectId> = (0..3)
        .map(|_| kit::into_graveyard(&mut e, P0, angel))
        .collect();

    investigate(&mut e, 1, &evidence[..1]);
    assert_eq!(kit::zone_of(&e, evidence[0]), Zone::Exile);
    assert_eq!(pt(&e, hero), (2, 3), "not a Detective yet");

    investigate(&mut e, 0, &evidence[1..2]);
    assert_eq!(pt(&e, hero), (4, 4));
    assert!(keywords(&e, hero).contains(KeywordSet::VIGILANCE));
    assert!(!keywords(&e, other).contains(KeywordSet::INDESTRUCTIBLE));

    investigate(&mut e, 1, &evidence[2..]);
    assert_eq!(pt(&e, hero), (5, 5));
    let chars = e.state().object(hero).unwrap().characteristics();
    assert!(chars.supertypes.contains(SupertypeSet::LEGENDARY));
    assert!(keywords(&e, hero).contains(KeywordSet::VIGILANCE));
    assert!(keywords(&e, other).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(!keywords(&e, hero).contains(KeywordSet::INDESTRUCTIBLE));
}
