//! `csp/thermopod.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn thermopod() -> CardIndex {
    card_index("c886fa01-bcee-4c73-9c46-2328711fc4f0")
}

/// Sacrificing a creature adds `{R}` from a snow source, which can pay `{S}` to
/// give Thermopod haste on the turn it enters.
#[test]
fn thermopod_sacrifices_creature_for_snow_red_and_gains_haste() {
    let mut e = lk::game(SEED, &[grizzly_bears()], &[], &[thermopod()], &[]);
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 4), (ManaColor::Red, 1)],
    );
    lk::cast_at(&mut e, lk::P0, thermopod(), &[], &[]);
    let pod = lk::obj(&e, lk::P0, thermopod());
    assert!(!keywords(&e, pod).contains(KeywordSet::HASTE));

    // Ability 0: Sacrifice Bear -> adds {R} (snow mana, since Thermopod is snow).
    activate(&mut e, lk::P0, thermopod(), 0);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bear],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Red), 1);

    // Ability 1: Spend that {S} to grant Thermopod haste and attack immediately.
    lk::use_ability(&mut e, lk::P0, thermopod(), 1, &[], &[]);
    assert!(keywords(&e, pod).contains(KeywordSet::HASTE));
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&pod));
}
