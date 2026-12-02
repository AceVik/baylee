//! `cards/creatures/promo_w2a/hydromorph_gull.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn hydromorph_gull() -> CardIndex {
    card_index("124fea1b-c0e9-4e56-b026-82dddee0d36e")
}

/// Hydromorph Gull ({3}{U}{U} 3/3 Flying Elemental Bird):
/// "{U}, Sacrifice this creature: Counter target spell that targets a creature
/// you control."
#[test]
fn hydromorph_gull_has_flying_and_counters_spell_targeting_own_creature() {
    let mut e = lk::game(
        SEED,
        &[hydromorph_gull(), grizzly_bears()],
        &[],
        &[],
        &[lightning_bolt()],
    );
    let gull = lk::obj(&e, lk::P0, hydromorph_gull());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert!(keywords(&e, gull).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, gull), (3, 3));

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, &[bear], &[]);
    let bolt = on_stack(&e, lightning_bolt()).expect("Bolt on stack");

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::use_ability(&mut e, lk::P0, hydromorph_gull(), 0, &[bolt], &[]);

    assert_eq!(lk::zone_of(&e, gull), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
}

#[test]
fn hydromorph_gull_cannot_counter_spell_targeting_opponent_creature() {
    let mut e = lk::game(
        SEED,
        &[hydromorph_gull()],
        &[grizzly_bears()],
        &[],
        &[giant_growth()],
    );
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, lk::P1, giant_growth());
    lk::aim(&mut e, &[opp_bear], &[]);

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    assert!(
        !lk::offered(&e, hydromorph_gull(), lk::P0, 0),
        "Giant Growth targets opponent's creature, not one you control"
    );
}
