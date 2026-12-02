//! `cards/creatures/promo_w4/throat_slitter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn throat_slitter() -> CardIndex {
    card_index("56f782b7-d46c-4aa1-ae16-66d6401c72ae")
}

/// Throat Slitter ({4}{B} 2/2 Rat Ninja):
/// "Ninjutsu {2}{B}"
/// "Whenever this creature deals combat damage to a player, destroy target
/// nonblack creature that player controls."
#[test]
fn throat_slitter_ninjutsus_in_and_destroys_damaged_players_nonblack_creature() {
    let mut e = lk::game(
        SEED,
        &[ornithopter()],
        &[grizzly_bears(), scathe_zombies()],
        &[throat_slitter()],
        &[],
    );
    let thopter = lk::obj(&e, lk::P0, ornithopter());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_zombie = lk::obj(&e, lk::P1, scathe_zombies());

    let _offer = lk::attack(&mut e, &[thopter]);
    lk::block(&mut e, &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Black, 1)],
    );
    activate(&mut e, lk::P0, throat_slitter(), 0);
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
    let slitter = lk::obj(&e, lk::P0, throat_slitter());
    assert_eq!(pt(&e, slitter), (2, 2));

    // Combat damage trigger targets only nonblack creatures damaged player controls.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&opp_bear));
    assert!(
        !options.contains(&opp_zombie),
        "cannot target black creature"
    );
    lk::aim(&mut e, &[opp_bear], &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, opp_zombie), Zone::Battlefield);
}
