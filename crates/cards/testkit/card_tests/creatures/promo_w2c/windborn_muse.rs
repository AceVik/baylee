//! `cards/creatures/lgn/windborn_muse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn windborn_muse() -> CardIndex {
    card_index("75e09ac6-d789-4c4d-9aca-845d68f3899f")
}

/// Windborn Muse ({3}{W} 2/3 Spirit):
/// "Flying"
/// "Creatures can't attack you unless their controller pays {2} for each
/// creature they control that's attacking you."
#[test]
fn windborn_muse_taxes_only_attackers_against_you() {
    let mut e = lk::game(
        SEED,
        &[windborn_muse(), grizzly_bears()],
        &[grizzly_bears(), savannah_lions(), plains()],
        &[],
        &[],
    );
    let muse = lk::obj(&e, lk::P0, windborn_muse());
    let p0_bears = lk::obj(&e, lk::P0, grizzly_bears());
    let p1_bears = lk::obj(&e, lk::P1, grizzly_bears());
    let lions = lk::obj(&e, lk::P1, savannah_lions());

    assert_eq!(pt(&e, muse), (2, 3));
    assert!(keywords(&e, muse).contains(KeywordSet::FLYING));

    let _ = lk::attack(&mut e, &[p0_bears]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    reach_their_main_phase(&mut e, lk::P1);
    let offered = lk::attackers_offered(&mut e);
    assert!(!offered.contains(&p1_bears));
    assert!(!offered.contains(&lions));
    assert!(
        e.apply(
            lk::P1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(p1_bears, Defender::Player(lk::P0))],
            },
        )
        .is_err()
    );
    e.apply(lk::P1, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    lk::through_combat(&mut e);
}

#[test]
fn windborn_muse_allows_attack_when_controller_pays_two_per_attacker() {
    let mut e = lk::game(
        SEED,
        &[windborn_muse()],
        &[
            plains(),
            plains(),
            plains(),
            plains(),
            grizzly_bears(),
            savannah_lions(),
        ],
        &[],
        &[],
    );
    let p1_bears = lk::obj(&e, lk::P1, grizzly_bears());
    let lions = lk::obj(&e, lk::P1, savannah_lions());

    reach_their_main_phase(&mut e, lk::P1);
    let offered = lk::attackers_offered(&mut e);
    assert!(offered.contains(&p1_bears));
    assert!(offered.contains(&lions));

    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (p1_bears, Defender::Player(lk::P0)),
                (lions, Defender::Player(lk::P0)),
            ],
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

    assert_eq!(lk::life(&e, lk::P0), 16);
}
