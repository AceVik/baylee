//! Sisters of Stone Death — {4}{B}{B}{G}{G} — Legendary Creature — Gorgon (7/5)
//! "{G}: Target creature blocks Sisters of Stone Death this turn if able.
//!  {B}{G}: Exile target creature blocking or blocked by Sisters of Stone Death.
//!  {2}{B}: Put a creature card exiled with Sisters of Stone Death onto the battlefield
//!  under your control."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sisters_of_stone_death() -> CardIndex {
    card_index("38e64b15-47c0-4453-a51e-a53c1aebc8d0")
}

#[test]
fn sisters_lure_exile_combat_partner_and_reanimate_under_your_control() {
    let mut e = lk::game(
        40,
        &[sisters_of_stone_death()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let sisters = lk::obj(&e, lk::P0, sisters_of_stone_death());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::use_ability(&mut e, lk::P0, sisters_of_stone_death(), 0, &[bears], &[]);

    let _ = lk::attack(&mut e, &[sisters]);
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err()
    );
    lk::block(&mut e, &[(bears, sisters)]);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Green, 1)],
    );
    lk::use_ability(&mut e, lk::P0, sisters_of_stone_death(), 1, &[bears], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);

    lk::through_combat(&mut e);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, sisters_of_stone_death(), 2);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_none());
}
