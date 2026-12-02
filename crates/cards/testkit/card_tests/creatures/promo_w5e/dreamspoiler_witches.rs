//! `crates/cards/sets/2007/src/lrw/dreamspoiler_witches.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dreamspoiler_witches() -> CardIndex {
    card_index("822eb600-cfaf-4ea1-a016-0c1f0cfa6436")
}

#[test]
fn dreamspoiler_witches_shrinks_target_when_casting_on_opponents_turn() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[dreamspoiler_witches()])
            .battlefield(1, &[gray_ogre()])
            .hand(0, &[lightning_bolt()]),
    );
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    reach_their_main_phase(&mut e, p1);
    e.apply(p1, PlayerAction::PassPriority).unwrap();

    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, lightning_bolt());
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![foe_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, foe_ogre), (1, 1));

    reach_their_main_phase(&mut e, p0);
    assert_eq!(pt(&e, foe_ogre), (2, 2));
}
