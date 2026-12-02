//! `crates/cards/sets/2002/src/jud/genesis.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn genesis() -> CardIndex {
    card_index("15afdd88-05fc-4335-8a55-c6ee702f3bef")
}

/// Builds a game with Genesis, Grizzly Bears, and a Forest in P0's graveyard
/// plus three Forests on P0's battlefield, advanced across P1's turn to P0's
/// upkeep trigger target choice.
fn genesis_asking_in_upkeep() -> (Engine<RegistryLookup>, ObjectId, ObjectId, ObjectId) {
    let mut e = lk::game(
        SEED,
        &[
            genesis(),
            index::GRIZZLY_BEARS,
            forest(),
            forest(),
            forest(),
        ],
        &[],
        &[],
        &[],
    );
    let gen_id = lk::obj(&e, lk::P0, genesis());
    let bears_id = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    bury(&mut e, &[gen_id, bears_id]);
    seed_graveyard(&mut e, lk::P0, 1);
    let gy_forest = *e
        .state()
        .zones
        .list(ZoneLocation::Graveyard(lk::P0))
        .iter()
        .find(|&&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == forest()))
        })
        .expect("Forest seeded into graveyard");

    // Cross P1's turn without triggering Genesis during opponent's upkeep.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(e.state().turn.active, lk::P0);
    assert_eq!(e.state().turn.step, Step::Upkeep);
    (e, gen_id, bears_id, gy_forest)
}

/// Genesis ({4}{G} 4/4 Incarnation):
/// "At the beginning of your upkeep, if this creature is in your graveyard,
/// you may pay {2}{G}. If you do, return target creature card from your
/// graveyard to your hand."
#[test]
fn genesis_triggers_only_from_graveyard_on_your_upkeep_and_returns_when_paid() {
    // Genesis on the battlefield does not trigger on your upkeep.
    let mut e_bf = lk::game(
        SEED,
        &[
            genesis(),
            index::GRIZZLY_BEARS,
            forest(),
            forest(),
            forest(),
        ],
        &[],
        &[],
        &[],
    );
    let bf_bears = lk::obj(&e_bf, lk::P0, index::GRIZZLY_BEARS);
    bury(&mut e_bf, &[bf_bears]);
    reach_their_main_phase(&mut e_bf, lk::P1);
    reach_their_main_phase(&mut e_bf, lk::P0);
    assert!(
        in_graveyard(&e_bf, lk::P0, index::GRIZZLY_BEARS).is_some(),
        "Genesis on the battlefield never triggered"
    );

    // Genesis in graveyard: pay {2}{G} -> returns target creature card to hand.
    let (mut e_pay, gen_id, bears_id, gy_forest) = genesis_asking_in_upkeep();
    let Pending::ChooseTargets { options, .. } = e_pay.pending().clone() else {
        unreachable!()
    };
    assert!(
        options.contains(&bears_id),
        "creature card in graveyard is legal"
    );
    assert!(options.contains(&gen_id), "Genesis may target itself");
    assert!(
        !options.contains(&gy_forest),
        "noncreature land card is excluded"
    );

    lk::aim(&mut e_pay, &[bears_id], &[]);
    pass_until(&mut e_pay, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    e_pay.apply(lk::P0, PlayerAction::YesNo(true)).unwrap();
    tap_all_mana(&mut e_pay, lk::P0);
    e_pay.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::settle(&mut e_pay);

    assert!(in_hand(&e_pay, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&e_pay, lk::P0, index::GRIZZLY_BEARS).is_none());
    assert!(in_graveyard(&e_pay, lk::P0, genesis()).is_some());

    // Declining {2}{G} leaves the targeted creature card in the graveyard.
    let (mut e_no, _, bears_no, _) = genesis_asking_in_upkeep();
    lk::aim(&mut e_no, &[bears_no], &[]);
    pass_until(&mut e_no, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    e_no.apply(lk::P0, PlayerAction::YesNo(false)).unwrap();
    lk::settle(&mut e_no);

    assert!(in_graveyard(&e_no, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert!(in_hand(&e_no, lk::P0, index::GRIZZLY_BEARS).is_none());
}
