//! `crates/cards/sets/2007/src/lrw/nightshade_stinger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nightshade_stinger() -> CardIndex {
    card_index("c57edca9-b71e-4ec1-84d5-4b178969ccb7")
}

#[test]
fn nightshade_stinger_flies_and_cannot_block() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[nightshade_stinger()])
            .battlefield(1, &[serra_angel()]),
    );
    let stinger = on_battlefield(&e, p0, nightshade_stinger()).expect("Stinger");
    let angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");
    assert!(keywords(&e, stinger).contains(KeywordSet::FLYING));
    assert!(keywords(&e, stinger).contains(KeywordSet::CANT_BLOCK));

    reach_their_main_phase(&mut e, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(angel, Defender::Player(p0))],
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
