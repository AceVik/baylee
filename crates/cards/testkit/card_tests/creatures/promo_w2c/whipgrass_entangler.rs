//! `cards/creatures/lgn/whipgrass_entangler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::turn::Step;

fn whipgrass_entangler() -> CardIndex {
    card_index("098bbee7-df65-4167-9c65-ffa14fc0c6cc")
}

/// Whipgrass Entangler ({2}{W} 1/3 Human Cleric):
/// "{1}{W}: Until end of turn, target creature gains 'This creature can't
/// attack or block unless its controller pays {1} for each Cleric on the
/// battlefield.'"
#[test]
fn whipgrass_entangler_taxes_blocking_and_attacking_when_unpaid() {
    let mut e = lk::game(
        SEED,
        &[whipgrass_entangler(), samite_healer(), grizzly_bears()],
        &[savannah_lions()],
        &[],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let lions = lk::obj(&e, lk::P1, savannah_lions());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, whipgrass_entangler(), 0);
    lk::aim(&mut e, &[lions], &[]);
    lk::settle(&mut e);

    let offer = lk::attack(&mut e, &[bears]);
    assert!(
        !lk::may_block(&offer, lions, bears),
        "0 mana cannot pay {{2}} block tax (2 Clerics on battlefield)"
    );
    assert!(
        e.apply(
            lk::P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(lions, bears)],
            },
        )
        .is_err()
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P1
            && e.state().turn.step == Step::CombatBegin
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, whipgrass_entangler(), 0);
    lk::aim(&mut e, &[lions], &[]);
    lk::settle(&mut e);

    let p1_attackers = lk::attackers_offered(&mut e);
    assert!(!p1_attackers.contains(&lions));
    assert!(
        e.apply(
            lk::P1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(lions, Defender::Player(lk::P0))],
            },
        )
        .is_err()
    );
    e.apply(lk::P1, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert!(lk::attackers_offered(&mut e).contains(&lions));
}

#[test]
fn whipgrass_entangler_tax_allows_combat_once_paid() {
    let mut e = lk::game(
        SEED,
        &[whipgrass_entangler(), samite_healer()],
        &[plains(), plains(), savannah_lions()],
        &[],
        &[],
    );
    let lions = lk::obj(&e, lk::P1, savannah_lions());

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P1
            && e.state().turn.step == Step::Main
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, whipgrass_entangler(), 0);
    lk::aim(&mut e, &[lions], &[]);
    lk::settle(&mut e);

    let p1_attackers = lk::attackers_offered(&mut e);
    assert!(p1_attackers.contains(&lions));
    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(lions, Defender::Player(lk::P0))],
        },
    )
    .unwrap();
    tap_all_mana(&mut e, lk::P1);
    e.apply(lk::P1, PlayerAction::PassPriority).unwrap();

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P0), 18);
}
