//! `crates/cards/sets/2008/src/shm/ashenmoor_gouger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ashenmoor_gouger() -> CardIndex {
    card_index("eaedc09f-43b8-42db-a645-0ac3baf1de12")
}

#[test]
fn ashenmoor_gouger_is_four_four_and_cannot_block() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[ashenmoor_gouger()])
            .battlefield(1, &[gray_ogre()]),
    );
    let gouger = on_battlefield(&e, p0, ashenmoor_gouger()).expect("Gouger");
    let ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    assert_eq!(pt(&e, gouger), (4, 4));
    assert!(keywords(&e, gouger).contains(KeywordSet::CANT_BLOCK));

    reach_their_main_phase(&mut e, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(p0))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        panic!("expected ChooseBlockers, got {:?}", e.pending());
    };
    assert!(blockers.is_empty());
}
