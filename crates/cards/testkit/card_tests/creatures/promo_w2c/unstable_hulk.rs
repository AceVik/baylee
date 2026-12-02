//! `cards/creatures/lgn/unstable_hulk.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn unstable_hulk() -> CardIndex {
    card_index("8d01c85c-5f83-4514-b81c-4165051d5722")
}

/// Unstable Hulk ({1}{R}{R} 2/2 Goblin Mutant):
/// "Morph {3}{R}{R}"
/// "When this creature is turned face up, it gets +6/+6 and gains trample
/// until end of turn. You skip your next turn."
#[test]
fn unstable_hulk_morph_pumps_tramples_and_skips_next_turn() {
    let mut e = lk::game(SEED, &[], &[llanowar_elves()], &[unstable_hulk()], &[]);
    let hero = lk::obj(&e, lk::P1, llanowar_elves());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, unstable_hulk());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let hulk = lk::obj(&e, lk::P0, unstable_hulk());

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: hulk,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(pt(&e, hulk), (8, 8));
    assert!(keywords(&e, hulk).contains(KeywordSet::TRAMPLE));

    let _ = lk::attack(&mut e, &[hulk]);
    lk::block(&mut e, &[(hero, hulk)]);
    loop {
        pass_until(&mut e, |e| {
            e.state().turn.phase == Phase::SecondMain
                || matches!(e.pending(), Pending::ChooseNumber { .. })
        });
        if let Pending::ChooseNumber { player, min, .. } = e.pending().clone() {
            e.apply(player, PlayerAction::ChooseNumber(min)).unwrap();
        } else {
            break;
        }
    }

    assert!(in_graveyard(&e, lk::P1, llanowar_elves()).is_some());
    assert_eq!(lk::life(&e, lk::P1), 13);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, hulk), (2, 2));
    assert!(!keywords(&e, hulk).contains(KeywordSet::TRAMPLE));

    let turn_before = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > turn_before && e.state().turn.phase == Phase::FirstMain
    });
    assert_eq!(
        e.state().turn.active,
        lk::P1,
        "P0 skipped their next turn so P1 takes consecutive turns"
    );
}
