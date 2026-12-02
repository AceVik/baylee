//! `cards/artifacts/.../warden_of_the_wall.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn warden_of_the_wall() -> CardIndex {
    card_index("5d66c2b9-6011-4168-b468-0bde50bac37e")
}

/// Enters tapped, taps for `{C}`, and during opponents' turns becomes a 2/3
/// Gargoyle artifact creature with flying.
#[test]
fn warden_of_the_wall_enters_tapped_makes_c_and_animates_only_on_other_turns() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains()])
        .battlefield(1, &[air_elemental()])
        .hand(0, &[warden_of_the_wall()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, warden_of_the_wall());
    pass_until(&mut engine, stack_is_empty);

    let warden = on_battlefield(&engine, p0, warden_of_the_wall()).expect("Warden on board");
    assert!(is_tapped(&engine, warden));
    assert!(!types(&engine, warden).contains(TypeSet::CREATURE));

    // Next p0 turn: untapped on your turn, stays a non-creature artifact and taps for {C}.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    assert!(!is_tapped(&engine, warden));
    assert!(!types(&engine, warden).contains(TypeSet::CREATURE));

    // Advance to p1's turn with Warden untapped: 2/3 Gargoyle artifact creature with flying.
    let opp_flyer = on_battlefield(&engine, p1, air_elemental()).expect("Air Elemental on board");
    reach_their_main_phase(&mut engine, p1);
    let warden_types = types(&engine, warden);
    assert!(warden_types.contains(TypeSet::ARTIFACT) && warden_types.contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, warden), (2, 3));
    assert!(keywords(&engine, warden).contains(KeywordSet::FLYING));
    assert!(
        engine
            .state()
            .object(warden)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::GARGOYLE)
    );

    // Can block p1's flying Air Elemental.
    let blocks = attack_and_collect_blocks(&mut engine, opp_flyer, p0);
    assert!(
        blocks
            .iter()
            .any(|opt| opt.blocker == warden && opt.attackers.contains(&opp_flyer))
    );
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // Back on p0's turn: reverts to non-creature artifact and produces {C}.
    assert!(walk_to_own_main(&mut engine, p0));
    assert!(!types(&engine, warden).contains(TypeSet::CREATURE));
    activate(&mut engine, p0, warden_of_the_wall(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );
}
