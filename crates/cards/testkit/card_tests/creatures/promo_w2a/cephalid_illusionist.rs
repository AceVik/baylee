//! `cards/creatures/promo_w2a/cephalid_illusionist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cephalid_illusionist() -> CardIndex {
    card_index("3c3067c4-0ae0-4c6a-9174-e3c981a20235")
}

/// Cephalid Illusionist ({1}{U} 1/1 Octopus Wizard):
/// "Whenever this creature becomes the target of a spell or ability, mill three
/// cards."
/// "{2}{U}, {T}: Prevent all combat damage that would be dealt to and dealt by
/// target creature you control this turn."
#[test]
fn cephalid_illusionist_mills_three_when_targeted_by_spell_or_ability() {
    let mut e = lk::game(SEED, &[cephalid_illusionist()], &[], &[giant_growth()], &[]);
    let illus = lk::obj(&e, lk::P0, cephalid_illusionist());
    let lib_before = library_size(&e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[illus], &[]);
    assert_eq!(
        library_size(&e, lk::P0),
        lib_before - 3,
        "spell targeting Illusionist milled three cards"
    );

    // Targeting itself with its own activated ability also triggers the mill.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    lk::use_ability(&mut e, lk::P0, cephalid_illusionist(), 1, &[illus], &[]);
    assert_eq!(
        library_size(&e, lk::P0),
        lib_before - 6,
        "ability targeting Illusionist milled another three cards"
    );
}

#[test]
fn cephalid_illusionist_prevents_combat_damage_only_for_own_creature() {
    let mut e = lk::game(
        SEED,
        &[cephalid_illusionist(), grizzly_bears()],
        &[grizzly_bears()],
        &[lightning_bolt()],
        &[],
    );
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    activate(&mut e, lk::P0, cephalid_illusionist(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&my_bear));
    assert!(
        !options.contains(&opp_bear),
        "ability targets only a creature you control"
    );
    lk::aim(&mut e, &[my_bear], &[]);
    lk::settle(&mut e);

    // Combat damage dealt to and by my_bear is prevented: both Bears survive.
    let _ = lk::attack(&mut e, &[my_bear]);
    lk::block(&mut e, &[(opp_bear, my_bear)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, my_bear), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, my_bear), 0);
    assert_eq!(lk::damage_on(&e, opp_bear), 0);

    // Noncombat damage is NOT prevented.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[my_bear], &[]);
    assert_eq!(
        lk::zone_of(&e, my_bear),
        Zone::Graveyard,
        "noncombat damage from Lightning Bolt is not prevented"
    );
}
