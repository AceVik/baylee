//! `cards/creatures/promo_w2a/serpentine_basilisk.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn serpentine_basilisk() -> CardIndex {
    card_index("bf0f3d2a-6b6a-4822-888d-1d897a8b5aea")
}

/// Serpentine Basilisk ({2}{G}{G} 2/3 Basilisk):
/// "Whenever this creature deals combat damage to a creature, destroy that
/// creature at end of combat."
/// "Morph {1}{G}{G}"
#[test]
fn serpentine_basilisk_destroys_damaged_creature_at_end_of_combat() {
    let mut e = lk::game(SEED, &[serpentine_basilisk()], &[craw_wurm()], &[], &[]);
    let basilisk = lk::obj(&e, lk::P0, serpentine_basilisk());
    let wurm = lk::obj(&e, lk::P1, craw_wurm());

    let _ = lk::attack(&mut e, &[basilisk]);
    lk::block(&mut e, &[(wurm, basilisk)]);
    // Stop in CombatDamage step before EndOfCombat: Craw Wurm (6/4) took only 2 damage
    // and is still alive until EndOfCombat destroys it.
    lk::to_step(&mut e, lk::P0, Step::CombatDamage);
    assert_eq!(lk::zone_of(&e, basilisk), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, wurm),
        Zone::Battlefield,
        "delayed destroy fires at end of combat, not during combat damage"
    );

    lk::through_combat(&mut e);
    assert_eq!(
        lk::zone_of(&e, wurm),
        Zone::Graveyard,
        "Craw Wurm was destroyed at end of combat"
    );
}

#[test]
fn serpentine_basilisk_morph_casts_face_down_and_turns_face_up_for_1gg() {
    let mut e = lk::game(SEED, &[], &[], &[serpentine_basilisk()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, serpentine_basilisk());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let basilisk = lk::obj(&e, lk::P0, serpentine_basilisk());
    assert!(
        e.state()
            .object(basilisk)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, basilisk), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: basilisk,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {1}{G}{G} turns face up");
    assert_eq!(pt(&e, basilisk), (2, 3));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}
