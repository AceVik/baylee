//! `cards/creatures/promo_w2a/hydromorph_guardian.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn hydromorph_guardian() -> CardIndex {
    card_index("c426c2b0-82fa-4ea0-bbdb-3a40e60c495e")
}

/// Hydromorph Guardian ({2}{U} 2/2 Elemental):
/// "{U}, Sacrifice this creature: Counter target spell that targets a creature
/// you control."
#[test]
fn hydromorph_guardian_counters_spell_targeting_creature_you_control() {
    let mut e = lk::game(
        SEED,
        &[hydromorph_guardian(), grizzly_bears()],
        &[],
        &[],
        &[lightning_bolt()],
    );
    let guardian = lk::obj(&e, lk::P0, hydromorph_guardian());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, &[bear], &[]);
    let bolt = on_stack(&e, lightning_bolt()).expect("Bolt on stack");

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::use_ability(&mut e, lk::P0, hydromorph_guardian(), 0, &[bolt], &[]);

    assert_eq!(lk::zone_of(&e, guardian), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, bear),
        Zone::Battlefield,
        "countered Lightning Bolt saved Grizzly Bears"
    );
}

#[test]
fn hydromorph_guardian_cannot_target_spell_targeting_a_player() {
    let mut e = lk::game(
        SEED,
        &[hydromorph_guardian(), grizzly_bears()],
        &[],
        &[],
        &[lightning_bolt()],
    );

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, &[], &[lk::P0]);

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    assert!(
        !lk::offered(&e, hydromorph_guardian(), lk::P0, 0),
        "Bolt targets a player, not a creature you control"
    );
}
