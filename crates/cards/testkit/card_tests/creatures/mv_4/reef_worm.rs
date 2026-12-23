//! Reef Worm: each death leaves something bigger, three times.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

const WORM: CardIndex = index::REEF_WORM;
const MURDER: CardIndex = index::MURDER;

#[test]
fn a_fish_a_whale_and_a_kraken_follow_the_worm() {
    let mut e = kit::game_now(SEED, &[WORM], &[], &[MURDER; 4], &[]);
    let mut victim = kit::obj(&e, P0, WORM);
    let mut seen = vec![];
    for _ in 0..4 {
        kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        kit::cast_at(&mut e, P0, MURDER, &[victim], &[]);
        let left = tokens_of(&e, P0);
        assert!(left.len() < 2, "one after the other");
        let Some(next) = left.first() else { break };
        victim = *next;
        let object = e.state().object(victim).unwrap();
        seen.push((object.characteristics().name.to_string(), pt(&e, victim)));
    }
    let expected = [("Fish", (3, 3)), ("Whale", (6, 6)), ("Kraken", (9, 9))];
    assert_eq!(seen, expected.map(|(name, size)| (name.to_owned(), size)));
    assert!(tokens_of(&e, P0).is_empty(), "nothing follows the Kraken");
}
