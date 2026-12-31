#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn flesh_reads_the_exiled_cards_power() {
    let card = card_index("0741151a-fec0-4ed3-9295-0d0f56d24165");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS],
            &[],
            &[card],
            &[index::COLOSSAL_DREADMAW],
        );
        let target = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let grave = lk::into_graveyard(&mut e, P1, index::COLOSSAL_DREADMAW);
        lk::float(&mut e, P0, &[(ManaColor::Green, 4), (ManaColor::Black, 1)]);
        cast_front_face(&mut e, P0, card);
        lk::aim(&mut e, &[grave], &[]);
        lk::aim(&mut e, &[target], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, grave), Zone::Exile);
        assert_eq!(
            counters_on(&e, target, CounterKind::P1P1),
            if revision >= 9 { 6 } else { 2 }
        );
    }
}
