//! The comparison uses the departed creature's last power (CR 608.2h).

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn a_smaller_creature_leaving_does_not_redirect_its_counter_to_shelinda() {
    let shelinda = card_index("b06c9a4b-f309-45b3-ae5b-0ce3f067a5cb");
    for (revision, grow, elves_counters, own) in [
        (RULES_REVISION, false, 1, 0),
        (RULES_REVISION, true, 1, 1),
        (8, false, 2, 0),
    ] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[shelinda],
            &[],
            &[
                index::LLANOWAR_ELVES,
                index::CLOUDSHIFT,
                index::GIANT_GROWTH,
            ],
            &[],
        );
        let source = lk::obj(&e, P0, shelinda);
        assert!(keywords(&e, source).contains(KeywordSet::LIFELINK));
        let elves = in_hand(&e, P0, index::LLANOWAR_ELVES).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        counter_trigger::enter(&mut e, elves);
        if grow {
            cast_with_floating(&mut e, P0, index::GIANT_GROWTH);
            lk::aim(&mut e, &[elves], &[]);
            pass_until(&mut e, |e| power_of(e, elves) == Some(4));
        }
        let trigger = counter_trigger::blink(&mut e, source, elves);
        assert_eq!(counters_on(&e, elves, CounterKind::P1P1), 1, "new entry");
        counter_trigger::resolve(&mut e, trigger);
        assert_eq!(counters_on(&e, elves, CounterKind::P1P1), elves_counters);
        assert_eq!(counters_on(&e, source, CounterKind::P1P1), own);
    }
}
