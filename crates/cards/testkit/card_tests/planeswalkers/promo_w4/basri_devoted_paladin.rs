//! `crates/cards/sets/2020/src/m21/basri_devoted_paladin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn basri_devoted_paladin() -> CardIndex {
    card_index("1601e553-31c2-4e04-9f0c-bc17e49eeff7")
}

#[test]
fn basri_grants_counter_vigilance_attack_trigger_and_flying_anthem() {
    let (mut e, p0, p1) =
        pw_start(Duel::new(SEED, plains()).battlefield(0, &[basri_devoted_paladin(), gray_ogre()]));
    let basri = on_battlefield(&e, p0, basri_devoted_paladin()).expect("Basri");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");

    activate(&mut e, p0, basri_devoted_paladin(), 0);
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, basri, CounterKind::Loyalty), 5);
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 1);
    assert!(keywords(&e, ogre).contains(KeywordSet::VIGILANCE));

    cross_turn(&mut e, p0, p1);
    assert!(!keywords(&e, ogre).contains(KeywordSet::VIGILANCE));
    activate(&mut e, p0, basri_devoted_paladin(), 1);
    pass_until(&mut e, stack_is_empty);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        eng.state().turn.phase == Phase::SecondMain && stack_is_empty(eng)
    });
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 2);
    assert_eq!(e.state().players[1].life, 16);

    set_loyalty(&mut e, p0, basri, 6);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, basri_devoted_paladin(), 2);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, ogre), (6, 6));
    assert!(keywords(&e, ogre).contains(KeywordSet::FLYING));
}
