//! `crates/cards/sets/2007/src/lrw/glen_elendra_pranksters.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn glen_elendra_pranksters() -> CardIndex {
    card_index("4b02df52-d6c0-4735-b2b8-d637cb41f0ba")
}

#[test]
fn glen_elendra_pranksters_bounces_own_creature_on_opponents_turn() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, island())
            .battlefield(0, &[glen_elendra_pranksters(), gray_ogre()])
            .hand(0, &[lightning_bolt()]),
    );
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    reach_their_main_phase(&mut e, p1);
    e.apply(p1, PlayerAction::PassPriority).unwrap();

    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, lightning_bolt());
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(ogre).expect("bounced Ogre").zone,
        Zone::Hand
    );
    assert_eq!(e.state().players[1].life, 17);
}
