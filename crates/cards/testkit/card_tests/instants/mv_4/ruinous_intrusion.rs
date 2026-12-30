#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn count_the_exiled_permanents_mana_value() {
    let card = card_index("4f945baa-40a9-4494-b2f9-f1926f3fec84");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS],
            &[index::SOL_RING],
            &[card],
            &[],
        );
        let target = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let ring = lk::obj(&e, P1, index::SOL_RING);
        lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
        cast_with_floating(&mut e, P0, card);
        lk::aim(&mut e, &[ring], &[]);
        lk::aim(&mut e, &[target], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, ring), Zone::Exile);
        assert_eq!(
            counters_on(&e, target, CounterKind::P1P1),
            if revision >= 9 { 1 } else { 2 }
        );
    }
}
