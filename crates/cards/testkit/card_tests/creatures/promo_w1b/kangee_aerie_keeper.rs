//! `crates/cards/sets/2000/src/inv/kangee_aerie_keeper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_core::generated::index;

fn kangee_aerie_keeper() -> CardIndex {
    card_index("555f9e75-8892-4c8e-9c5e-8ab14a589118")
}

/// Kangee, Aerie Keeper ({2}{W}{U} 2/2 Legendary Bird Wizard, Flying,
/// Kicker {X}{2}): when kicked, enters with X feather counters via ETB trigger
/// and pumps all other Bird creatures (yours and opponents') by +1/+1 per
/// feather counter without pumping itself or non-Birds.
#[test]
fn kangee_aerie_keeper_unkicked_gives_no_counters_and_kicked_pumps_other_birds() {
    // Unkicked: declines kicker, enters with 0 feather counters, leaves other Birds unchanged.
    let mut base = lk::game(
        SEED,
        &[index::SUNTAIL_HAWK],
        &[],
        &[kangee_aerie_keeper()],
        &[],
    );
    let base_hawk = lk::obj(&base, lk::P0, index::SUNTAIL_HAWK);
    lk::float(
        &mut base,
        lk::P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 6),
        ],
    );
    cast_with_floating(&mut base, lk::P0, kangee_aerie_keeper());
    lk::yes_no(&mut base, false);
    lk::settle(&mut base);

    let base_kangee = lk::obj(&base, lk::P0, kangee_aerie_keeper());
    assert!(keywords(&base, base_kangee).contains(KeywordSet::FLYING));
    assert_eq!(counters_on(&base, base_kangee, counters::FEATHER), 0);
    assert_eq!(pt(&base, base_kangee), (2, 2));
    assert_eq!(pt(&base, base_hawk), (1, 1));

    // Kicked with X = 2 ({2}{W}{U} + {2}{2} = {6}{W}{U}):
    // gets 2 feather counters, buffs your Bird and opponent's Bird by +2/+2,
    // does not buff itself or a non-Bird creature.
    let mut e = lk::game(
        SEED,
        &[index::SUNTAIL_HAWK, index::GRIZZLY_BEARS],
        &[index::STORM_CROW],
        &[kangee_aerie_keeper()],
        &[],
    );
    let my_bird = lk::obj(&e, lk::P0, index::SUNTAIL_HAWK);
    let my_bear = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let opp_bird = lk::obj(&e, lk::P1, index::STORM_CROW);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 6),
        ],
    );
    cast_with_floating(&mut e, lk::P0, kangee_aerie_keeper());
    lk::yes_no(&mut e, true);
    assert!(
        matches!(e.pending(), Pending::ChooseNumber { player, .. } if *player == lk::P0),
        "kicking Kangee asks for X, got {:?}",
        e.pending()
    );
    e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::settle(&mut e);

    let kangee = lk::obj(&e, lk::P0, kangee_aerie_keeper());
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "spent all 8 mana for X = 2");
    assert_eq!(counters_on(&e, kangee, counters::FEATHER), 2);
    assert_eq!(pt(&e, kangee), (2, 2), "Kangee does not buff itself");
    assert_eq!(pt(&e, my_bird), (3, 3), "your other Bird gets +2/+2");
    assert_eq!(pt(&e, opp_bird), (3, 4), "opponent's Bird also gets +2/+2");
    assert_eq!(pt(&e, my_bear), (2, 2), "non-Bird creature is untouched");
}
