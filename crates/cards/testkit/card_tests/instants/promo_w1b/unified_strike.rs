//! `cards/instants/promo_w1b/unified_strike.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn unified_strike() -> CardIndex {
    card_index("4649991c-4f2c-49c8-9e18-d0ae36328553")
}

#[test]
fn unified_strike_exiles_attacking_creature_counting_all_soldiers() {
    let mut engine = lk::game(
        SEED,
        &[index::ELITE_VANGUARD],
        &[index::ELITE_VANGUARD, grizzly_bears()],
        &[unified_strike()],
        &[],
    );
    let my_vanguard = lk::obj(&engine, lk::P0, index::ELITE_VANGUARD);
    let their_vanguard = lk::obj(&engine, lk::P1, index::ELITE_VANGUARD);
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    // P1 attacks with 2/2 Grizzly Bears only; 2 Soldiers on the battlefield (1 yours + 1 theirs).
    kit::attack_on_their_turn(&mut engine, lk::P1, &[bears], lk::P0);
    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, lk::P0, unified_strike());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected attacking creature target choice");
    };
    assert!(options.contains(&bears));
    assert!(
        !options.contains(&my_vanguard) && !options.contains(&their_vanguard),
        "non-attacking creatures cannot be targeted"
    );
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(kit::zone_of(&engine, bears), Zone::Exile);
    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_none());
}

#[test]
fn unified_strike_does_not_exile_when_power_exceeds_soldier_count() {
    let mut engine = lk::game(
        SEED,
        &[index::ELITE_VANGUARD],
        &[grizzly_bears()],
        &[unified_strike()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    // Power 2 > 1 Soldier on the battlefield.
    kit::attack_on_their_turn(&mut engine, lk::P1, &[bears], lk::P0);
    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut engine, lk::P0, unified_strike(), &[bears], &[]);
    lk::through_combat(&mut engine);

    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::life(&engine, lk::P0), 18);
}
