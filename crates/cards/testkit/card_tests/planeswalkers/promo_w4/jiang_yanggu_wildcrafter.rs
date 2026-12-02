//! `crates/cards/sets/2019/src/pwar/jiang_yanggu_wildcrafter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn jiang_yanggu_wildcrafter() -> CardIndex {
    card_index("04f2c320-dfcc-440a-9e24-3c2083d74e7c")
}

#[test]
fn jiang_yanggu_counter_grants_any_color_mana_ability() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[jiang_yanggu_wildcrafter(), gray_ogre(), serra_angel()]),
    );
    let yanggu = on_battlefield(&e, p0, jiang_yanggu_wildcrafter()).expect("Yanggu");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    let angel = on_battlefield(&e, p0, serra_angel()).expect("Angel");

    activate(&mut e, p0, jiang_yanggu_wildcrafter(), 1);
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, yanggu, CounterKind::Loyalty), 2);
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 1);

    cross_turn(&mut e, p0, p1);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority, got {:?}", e.pending());
    };
    let granted = baylee_engine::choice::granted_ability(0);
    assert!(legal.abilities.contains(&(ogre, granted)));
    assert!(!legal.abilities.iter().any(|&(s, _)| s == angel));

    e.apply(
        p0,
        PlayerAction::ActivateAbility {
            source: ogre,
            ability_index: granted,
        },
    )
    .unwrap();
    if matches!(e.pending(), Pending::ChooseColor { .. }) {
        e.apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
            .unwrap();
    }
    assert!(is_tapped(&e, ogre));
    assert_eq!(e.state().players[0].mana_pool.available(ManaColor::Blue), 1);
}
