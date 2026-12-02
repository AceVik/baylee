//! `cards/creatures/promo_w4/ink_eyes_servant_of_oni.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ink_eyes_servant_of_oni() -> CardIndex {
    card_index("5d520476-740a-4005-801e-472b24fa6497")
}

/// Ink-Eyes, Servant of Oni ({4}{B}{B} 5/4 Legendary Rat Ninja):
/// "Ninjutsu {3}{B}{B}"
/// "Whenever Ink-Eyes deals combat damage to a player, you may put target
/// creature card from that player's graveyard onto the battlefield under your
/// control."
/// "{1}{B}: Regenerate Ink-Eyes."
#[test]
fn ink_eyes_ninjutsus_in_and_reanimates_from_damaged_players_graveyard() {
    let mut e = lk::game(
        SEED,
        &[ornithopter()],
        &[grizzly_bears()],
        &[lightning_bolt(), ink_eyes_servant_of_oni()],
        &[],
    );
    let thopter = lk::obj(&e, lk::P0, ornithopter());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Put opponent's Grizzly Bears into P1's graveyard first.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[opp_bear], &[]);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);

    // Attack with Ornithopter, unblocked -> Ninjutsu Ink-Eyes for {3}{B}{B} (ability 0).
    let _offer = lk::attack(&mut e, &[thopter]);
    lk::block(&mut e, &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Black, 2)],
    );
    activate(&mut e, lk::P0, ink_eyes_servant_of_oni(), 0);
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

    let ink = lk::obj(&e, lk::P0, ink_eyes_servant_of_oni());
    assert_eq!(pt(&e, ink), (5, 4));
    assert_eq!(lk::zone_of(&e, thopter), Zone::Hand);

    // Combat damage deals 5 -> targets Grizzly Bears in P1's graveyard -> reanimates under P0!
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 15);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Battlefield);
    assert_eq!(
        e.state().object(opp_bear).unwrap().controller,
        lk::P0,
        "reanimated under Ink-Eyes's controller's control"
    );
}

#[test]
fn ink_eyes_regenerates_for_one_black() {
    let mut e = lk::game(SEED, &[ink_eyes_servant_of_oni()], &[], &[vindicate()], &[]);
    let ink = lk::obj(&e, lk::P0, ink_eyes_servant_of_oni());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Black, 1)],
    );
    lk::use_ability(&mut e, lk::P0, ink_eyes_servant_of_oni(), 2, &[], &[]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[ink], &[]);
    assert_eq!(lk::zone_of(&e, ink), Zone::Battlefield);
    assert!(lk::tapped(&e, ink));
}
