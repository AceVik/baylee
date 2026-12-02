//! `crates/cards/sets/2019/src/pwar/nissa_who_shakes_the_world.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nissa_who_shakes_the_world() -> CardIndex {
    card_index("5aa3abf1-d56b-4f42-8c84-7e5a2c15ee0f")
}

#[test]
fn nissa_doubles_forest_mana_animates_land_and_fetches_forests() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[nissa_who_shakes_the_world(), forest()])
            .hand(0, &[forest()]),
    );
    let nissa = on_battlefield(&e, p0, nissa_who_shakes_the_world()).expect("Nissa");
    let land = on_battlefield(&e, p0, forest()).expect("Forest");
    let _ = hand_to_library_top(&mut e, p0, forest());

    e.apply(p0, PlayerAction::ActivateManaAbility { source: land })
        .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().players[0].mana_pool.available(ManaColor::Green),
        2
    );
    assert!(is_tapped(&e, land));

    activate(&mut e, p0, nissa_who_shakes_the_world(), 1);
    choose_targets(&mut e, p0, vec![land], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, nissa, CounterKind::Loyalty), 6);
    assert!(!is_tapped(&e, land));
    assert!(types(&e, land).contains(TypeSet::CREATURE));
    assert_eq!(pt(&e, land), (3, 3));
    assert!(keywords(&e, land).contains(KeywordSet::VIGILANCE));
    assert!(keywords(&e, land).contains(KeywordSet::HASTE));

    set_loyalty(&mut e, p0, nissa, 8);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, nissa_who_shakes_the_world(), 2);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    let picked = options[0];
    choose_objects(&mut e, p0, vec![picked]);
    pass_until(&mut e, stack_is_empty);
    assert!(keywords(&e, land).contains(KeywordSet::INDESTRUCTIBLE));
    assert_eq!(
        e.state().object(picked).expect("fetched Forest").zone,
        Zone::Battlefield
    );
    assert!(is_tapped(&e, picked));
}
