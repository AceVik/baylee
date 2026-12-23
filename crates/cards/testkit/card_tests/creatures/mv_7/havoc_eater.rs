//! Havoc Eater: as big as what it stirs up.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("769c511c-37ce-4a9d-85f8-1ba91c2daf82")
}

/// "For each opponent, goad up to one target creature that opponent controls.
/// Put X +1/+1 counters on this creature, where X is the total power of
/// creatures goaded this way."
#[test]
fn it_grows_by_the_power_it_goads() {
    let angel = index::SERRA_ANGEL;
    let mut e = kit::game_now(SEED, &[], &[angel], &[card()], &[]);
    let theirs = kit::obj(&e, P1, angel);
    let eater = in_hand(&e, P0, card()).unwrap();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 5)],
    );
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[theirs], &[]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, eater, CounterKind::P1P1), 4);
    assert_eq!(pt(&e, eater), (7, 7));

    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    assert!(
        e.apply(P1, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "the goaded Angel attacks if able"
    );
}
