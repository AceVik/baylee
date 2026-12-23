//! Elesh Norn, played: damage to you or yours costs its controller, and the Etchings rebuild the board for her.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("650ed75c-20b0-45b8-a4d4-813e0369aaf1")
}

#[test]
fn damage_to_you_or_to_yours_is_paid_for() {
    let mut e = kit::game_now(SEED, &[card()], &[index::PRODIGAL_PYROMANCER], &[], &[]);
    let norn = kit::obj(&e, P0, card());
    kit::to_step(&mut e, P1, Step::Upkeep);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
    });
    activate(&mut e, P1, index::PRODIGAL_PYROMANCER, 0);
    kit::aim(&mut e, &[norn], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::damage_on(&e, norn), 1);
    assert_eq!(kit::life(&e, P1), 18, "no {{1}} to pay");
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    activate(&mut e, P1, index::PRODIGAL_PYROMANCER, 0);
    kit::aim(&mut e, &[], &[P0]);
    assert_eq!(kit::until_asked(&mut e), P1);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (19, 18), "paid");
}

#[test]
fn the_etchings_run_and_she_comes_back() {
    let mut e = kit::game_now(
        SEED,
        &[
            card(),
            gray_ogre(),
            grizzly_bears(),
            index::CENTAUR_COURSER,
            sol_ring(),
        ],
        &[craw_wurm()],
        &[],
        &[],
    );
    let wurm = kit::obj(&e, P1, craw_wurm());
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    activate(&mut e, P0, card(), 1);
    kit::resolve_with(&mut e, &[]);
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 5);
    for token in &tokens {
        assert_eq!(
            pt(&e, *token),
            (2, 2),
            "0/0 with two counters, already transformed"
        );
    }
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
    });
    let double = baylee_cards_dsl::KeywordSet::DOUBLE_STRIKE;
    assert_eq!(pt(&e, tokens[0]), (3, 3));
    assert!(keywords(&e, tokens[0]).contains(double));
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
    assert_eq!(tokens_of(&e, P0).len(), 5, "artifacts and Phyrexians stay");
    let norn = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, norn), (3, 5), "front face up");
}
