//! `crates/cards/sets/2008/src/mor/lunk_errant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lunk_errant() -> CardIndex {
    card_index("1c2445b4-e8be-452c-950d-f42e549daf9a")
}

#[test]
fn lunk_errant_pumps_and_tramples_only_when_attacking_alone() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[lunk_errant(), gray_ogre()])
            .battlefield(1, &[llanowar_elves()]),
    );
    let errant = on_battlefield(&e, p0, lunk_errant()).expect("Errant");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    let blocker = on_battlefield(&e, p1, llanowar_elves()).expect("opp Elf");

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(errant, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, errant), (5, 5));
    assert!(keywords(&e, errant).contains(KeywordSet::TRAMPLE));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    e.apply(
        p1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(blocker, errant)],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 16);

    cross_turn(&mut e, p0, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(errant, Defender::Player(p1)), (ogre, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, errant), (4, 4));
}
