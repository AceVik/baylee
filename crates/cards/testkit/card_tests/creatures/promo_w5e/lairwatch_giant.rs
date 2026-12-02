//! `crates/cards/sets/2007/src/lrw/lairwatch_giant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lairwatch_giant() -> CardIndex {
    card_index("dac0dc4c-acf3-40de-b6b5-963ff4176d3a")
}

#[test]
fn lairwatch_giant_blocks_two_attackers_and_gains_first_strike() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[lairwatch_giant()])
            .battlefield(1, &[gray_ogre(), gray_ogre()]),
    );
    let giant = on_battlefield(&e, p0, lairwatch_giant()).expect("Lairwatch Giant");
    let ogres = all_on_battlefield(&e, p1, gray_ogre());
    assert_eq!(ogres.len(), 2);

    reach_their_main_phase(&mut e, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p1,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (ogres[0], Defender::Player(p0)),
                (ogres[1], Defender::Player(p0)),
            ],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareBlockers {
            blockers: vec![(giant, ogres[0]), (giant, ogres[1])],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert!(keywords(&e, giant).contains(KeywordSet::FIRST_STRIKE));
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseNumber { .. })
    });
    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    e.apply(player, PlayerAction::ChooseNumber(2_u32.clamp(min, max)))
        .unwrap();
    finish_combat(&mut e);

    assert_eq!(
        e.state().object(giant).expect("Giant survived").zone,
        Zone::Battlefield
    );
    assert_eq!(
        e.state().object(ogres[0]).expect("Ogre 0 died").zone,
        Zone::Graveyard
    );
    assert_eq!(
        e.state().object(ogres[1]).expect("Ogre 1 died").zone,
        Zone::Graveyard
    );
    assert_eq!(e.state().players[0].life, 20);
}
