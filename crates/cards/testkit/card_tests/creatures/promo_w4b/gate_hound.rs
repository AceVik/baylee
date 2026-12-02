//! `crates/cards/sets/2005/src/rav/gate_hound.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gate_hound() -> CardIndex {
    card_index("762e01d8-c16a-44b8-8ba0-052d1a2f312f")
}

/// Gate Hound ({2}{W} 1/1 Dog):
/// "Creatures you control have vigilance as long as this creature is
/// enchanted."
#[test]
fn gate_hound_grants_vigilance_to_your_creatures_while_enchanted() {
    let mut e = lk::game(
        SEED,
        &[gate_hound(), index::GRIZZLY_BEARS],
        &[index::SCATHE_ZOMBIES],
        &[index::HOLY_STRENGTH],
        &[],
    );
    let hound = lk::obj(&e, lk::P0, gate_hound());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    // Unenchanted: no Vigilance.
    assert!(!keywords(&e, hound).contains(KeywordSet::VIGILANCE));
    assert!(!keywords(&e, bears).contains(KeywordSet::VIGILANCE));

    // Enchant Gate Hound with Holy Strength -> your creatures gain Vigilance, opponent's do not.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, index::HOLY_STRENGTH, &[hound], &[]);

    assert!(keywords(&e, hound).contains(KeywordSet::VIGILANCE));
    assert!(keywords(&e, bears).contains(KeywordSet::VIGILANCE));
    assert!(!keywords(&e, zombies).contains(KeywordSet::VIGILANCE));

    lk::attack(&mut e, &[bears]);
    assert!(!lk::tapped(&e, bears), "Bears attacks without tapping");
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
}
