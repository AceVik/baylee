//! Each entry has its own power and its own counter instruction.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn only_the_new_trigger_doubles_the_returned_creature() {
    let brawler = card_index("b653db44-ddae-44e8-8fa6-6af3232cd586");
    for (revision, expected) in [(RULES_REVISION, 2), (8, 4)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[brawler],
            &[],
            &[index::GRIZZLY_BEARS, index::CLOUDSHIFT],
            &[],
        );
        let source = lk::obj(&e, P0, brawler);
        let bear = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        counter_trigger::enter(&mut e, bear);
        let trigger = counter_trigger::blink(&mut e, source, bear);
        assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 2);
        counter_trigger::resolve(&mut e, trigger);
        assert_eq!(counters_on(&e, bear, CounterKind::P1P1), expected);
    }
}

#[test]
fn a_plotted_brawler_reads_power_when_the_trigger_resolves() {
    let brawler = card_index("b653db44-ddae-44e8-8fa6-6af3232cd586");
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[brawler, index::GRIZZLY_BEARS, index::GIANT_GROWTH],
        &[],
    );
    let source = in_hand(&e, P0, brawler).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index: baylee_engine::choice::PLOT_CARD,
        },
    )
    .unwrap();
    assert_eq!(lk::zone_of(&e, source), Zone::Exile);
    lk::next_main(&mut e, P0);
    e.apply(P0, PlayerAction::CastSpell { card: source })
        .unwrap();
    lk::settle(&mut e);
    assert!(keywords(&e, source).contains(KeywordSet::REACH.union(KeywordSet::TRAMPLE)));
    assert_eq!(counters_on(&e, source, CounterKind::P1P1), 0);
    let bear = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    counter_trigger::enter(&mut e, bear);
    lk::cast_at(&mut e, P0, index::GIANT_GROWTH, &[bear], &[]);
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 5);
}
