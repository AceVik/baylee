//! `crates/cards/sets/2007/src/lrw/bog_hoodlums.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bog_hoodlums() -> CardIndex {
    card_index("c48ce36d-46c3-4432-8711-1b10f12efc90")
}

#[test]
fn bog_hoodlums_cannot_block_and_grows_on_clash_win() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[gray_ogre()])
            .hand(1, &[bog_hoodlums(), serra_angel()]),
    );
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    reach_their_main_phase(&mut e, p1);
    let _ = hand_to_library_top(&mut e, p1, serra_angel());
    float_all_mana(&mut e, p1, 6);
    cast_with_floating(&mut e, p1, bog_hoodlums());
    settle_clash(&mut e);
    let hoodlums = on_battlefield(&e, p1, bog_hoodlums()).expect("Bog Hoodlums");
    assert_eq!(pt(&e, hoodlums), (5, 2));

    reach_their_main_phase(&mut e, p0);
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
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        panic!("expected ChooseBlockers, got {:?}", e.pending());
    };
    assert!(blockers.is_empty());
}
