//! `cards/creatures/promo_w4/mistblade_shinobi.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn mistblade_shinobi() -> CardIndex {
    card_index("16856e22-6f9e-4f8e-b4ee-622a7c2ee453")
}

/// Mistblade Shinobi ({2}{U} 1/1 Human Ninja):
/// "Ninjutsu {U}"
/// "Whenever this creature deals combat damage to a player, you may return
/// target creature that player controls to its owner's hand."
#[test]
fn mistblade_shinobi_ninjutsus_in_and_bounces_damaged_players_creature() {
    let mut e = lk::game(
        SEED,
        &[ornithopter(), grizzly_bears()],
        &[grizzly_bears()],
        &[mistblade_shinobi()],
        &[],
    );
    let thopter = lk::obj(&e, lk::P0, ornithopter());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Attack with Ornithopter, unblocked -> Ninjutsu Mistblade Shinobi for {U}.
    let _offer = lk::attack(&mut e, &[thopter]);
    lk::block(&mut e, &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    activate(&mut e, lk::P0, mistblade_shinobi(), 0);
    let Pending::ChooseCards {
        player,
        prompt: ChoicePrompt::CostReturn,
        ..
    } = e.pending().clone()
    else {
        panic!("expected CostReturn prompt, got {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![thopter],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::zone_of(&e, thopter), Zone::Hand);
    let shinobi = lk::obj(&e, lk::P0, mistblade_shinobi());
    assert_eq!(pt(&e, shinobi), (1, 1));

    // Combat damage trigger targets only creatures damaged player controls.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&opp_bear));
    assert!(
        !options.contains(&my_bear),
        "only damaged player's creatures"
    );
    lk::aim(&mut e, &[opp_bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Hand);
}
