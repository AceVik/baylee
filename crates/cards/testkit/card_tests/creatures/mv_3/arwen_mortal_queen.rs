//! Arwen, Mortal Queen: gives up her indestructible counter for another
//! creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9519a4ea-c4a0-4127-b06a-aac9ffaf7a32")
}

/// "Arwen enters with an indestructible counter on her." and "{1}, Remove an
/// indestructible counter from Arwen: Another target creature gains
/// indestructible until end of turn. Put a +1/+1 counter and a lifelink
/// counter on that creature and a +1/+1 counter and a lifelink counter on
/// Arwen."
#[test]
fn she_gives_her_immortality_to_another_creature() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[bears], &[card()], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, bears));
    kit::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let arwen = kit::obj(&e, P0, card());
    assert_eq!(counters_on(&e, arwen, CounterKind::Indestructible), 1);
    assert!(keywords(&e, arwen).contains(KeywordSet::INDESTRUCTIBLE));

    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    activate(&mut e, P0, card(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert!(options.contains(&theirs), "any creature");
    assert!(!options.contains(&arwen), "another creature");
    kit::aim(&mut e, &[mine], &[]);
    kit::settle(&mut e);
    for id in [mine, arwen] {
        assert_eq!(pt(&e, id), (3, 3));
        assert_eq!(counters_on(&e, id, CounterKind::Lifelink), 1);
        assert!(keywords(&e, id).contains(KeywordSet::LIFELINK));
    }
    assert!(keywords(&e, mine).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(!keywords(&e, arwen).contains(KeywordSet::INDESTRUCTIBLE));
    assert_eq!(pt(&e, theirs), (2, 2));

    // The counter was the price, and there is no second one.
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(!kit::offered(&e, card(), P0, 0));

    // "Until end of turn": the counters stay, the immortality does not.
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, mine), (3, 3));
    assert!(!keywords(&e, mine).contains(KeywordSet::INDESTRUCTIBLE));
}
