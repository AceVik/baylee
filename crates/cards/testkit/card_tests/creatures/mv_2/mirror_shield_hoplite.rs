//! Mirror-Shield Hoplite, played: a backup ability is had twice, any other ability once.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("23f01235-b5a5-4b2e-a90b-b49fc0c7b18d")
}

#[test]
fn a_backup_ability_is_copied_once_a_turn() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[],
        &[index::GOLDEN_SCALE_AERONAUT, index::GOLDEN_SCALE_AERONAUT],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let hoplite = kit::obj(&e, P0, card());
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    let flying = baylee_cards_dsl::KeywordSet::FLYING;
    kit::float(&mut e, P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, P0, index::GOLDEN_SCALE_AERONAUT);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[ogre], &[]);
    kit::resolve_with(&mut e, &[hoplite]);
    let (a, b) = (counters_on(&e, ogre, p1p1), counters_on(&e, hoplite, p1p1));
    assert_eq!(a + b, 2, "the ability and its copy");
    assert!(keywords(&e, ogre).contains(flying));
    kit::float(&mut e, P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, P0, index::GOLDEN_SCALE_AERONAUT);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[ogre], &[]);
    kit::resolve_with(&mut e, &[hoplite]);
    assert_eq!(
        counters_on(&e, ogre, p1p1) + counters_on(&e, hoplite, p1p1),
        3,
        "once each turn"
    );
}
