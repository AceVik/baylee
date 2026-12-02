//! Vine Kami — {6}{G} — Creature — Spirit (4/4)
//! "Menace; Soulshift 6"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn vine_kami() -> CardIndex {
    card_index("e77923b9-7c72-4cc3-96dd-084908593a98")
}

fn venerable_kumo() -> CardIndex {
    card_index("3910a155-89dc-45fe-98ec-762e8e42f052")
}

fn thousand_legged_kami() -> CardIndex {
    card_index("2f3bd1fc-387e-41b7-b19b-62dd9fbe2d10")
}

#[test]
fn vine_kami_requires_two_blockers_with_menace_and_triggers_soulshift_6() {
    let mut e = lk::game(
        58,
        &[vine_kami()],
        &[grizzly_bears(), scathe_zombies()],
        &[venerable_kumo(), thousand_legged_kami()],
        &[],
    );
    let vine = lk::obj(&e, lk::P0, vine_kami());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    let kumo = hand_to_graveyard(&mut e, lk::P0, venerable_kumo());
    let eight_drop = hand_to_graveyard(&mut e, lk::P0, thousand_legged_kami());

    assert!(keywords(&e, vine).contains(KeywordSet::MENACE));
    let _ = lk::attack(&mut e, &[vine]);
    assert!(
        e.apply(
            lk::P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bears, vine)],
            },
        )
        .is_err()
    );
    lk::block(&mut e, &[(bears, vine), (zombies, vine)]);
    for _ in 0..100 {
        match e.pending().clone() {
            Pending::ChooseTargets { .. } => break,
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseNumber { player, max, .. } => {
                e.apply(player, PlayerAction::ChooseNumber(max)).unwrap();
            }
            other => panic!("unexpected before Soulshift target: {other:?}"),
        }
    }

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Soulshift 6 target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&kumo));
    assert!(!options.contains(&eight_drop));
    lk::aim(&mut e, &[kumo], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P0, vine_kami()).is_some());
    assert!(in_hand(&e, lk::P0, venerable_kumo()).is_some());
}
