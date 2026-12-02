//! `cards/creatures/jud/treacherous_vampire.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn treacherous_vampire() -> CardIndex {
    card_index("1d33d49f-ba12-4bf6-878b-04cee5d5b48d")
}

/// Treacherous Vampire ({4}{B} 4/4 Vampire):
/// "Flying"
/// "Whenever this creature attacks or blocks, sacrifice it unless you exile a
/// card from your graveyard."
/// "Threshold — As long as seven or more cards are in your graveyard, this
/// creature gets +2/+2 and has 'When this creature dies, you lose 6 life.'"
#[test]
fn treacherous_vampire_exiling_graveyard_card_on_attack_drops_below_threshold() {
    let mut e = lk::game(SEED, &[treacherous_vampire()], &[], &[], &[]);
    let vampire = lk::obj(&e, lk::P0, treacherous_vampire());
    seed_graveyard(&mut e, lk::P0, 7);
    lk::to_step(&mut e, lk::P0, Step::CombatBegin);

    assert!(keywords(&e, vampire).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, vampire), (6, 6));

    let offered = lk::attackers_offered(&mut e);
    assert!(offered.contains(&vampire));
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(vampire, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!("waited for CostExile choice");
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (0, 1));
    assert_eq!(options.len(), 7);

    let exiled = options[0];
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![exiled],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, exiled), Zone::Exile);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        6
    );
    assert_eq!(pt(&e, vampire), (4, 4));
    assert_eq!(lk::life(&e, lk::P1), 16);
}

#[test]
fn treacherous_vampire_empty_graveyard_sacrifices_on_attack_without_threshold_loss() {
    let mut e = lk::game(SEED, &[treacherous_vampire()], &[], &[], &[]);
    let vampire = lk::obj(&e, lk::P0, treacherous_vampire());

    let offered = lk::attackers_offered(&mut e);
    assert!(offered.contains(&vampire));
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(vampire, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P0, treacherous_vampire()).is_some());
    assert_eq!(lk::life(&e, lk::P0), 20);
}

#[test]
fn treacherous_vampire_declining_cost_on_block_with_threshold_sacrifices_and_loses_six() {
    let mut e = lk::game(SEED, &[treacherous_vampire()], &[grizzly_bears()], &[], &[]);
    let vampire = lk::obj(&e, lk::P0, treacherous_vampire());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    seed_graveyard(&mut e, lk::P0, 7);

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[(vampire, bears)]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P0, treacherous_vampire()).is_some());
    assert_eq!(lk::life(&e, lk::P0), 14);
}
