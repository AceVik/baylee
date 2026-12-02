//! `cards/sets/2008/src/ala/skill_borrower.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::event::Cause;

fn skill_borrower() -> CardIndex {
    card_index("9e862e4a-254d-4d39-b2cf-4beed6db761f")
}

#[test]
fn skill_borrower_gains_activated_ability_from_top_creature_only() {
    let mut e = lk::game(
        SEED,
        &[skill_borrower()],
        &[llanowar_elves()],
        &[index::PRODIGAL_SORCERER, forest()],
        &[],
    );
    let borrower = lk::obj(&e, lk::P0, skill_borrower());
    let elf = lk::obj(&e, lk::P1, llanowar_elves());
    let sorc_card = in_hand(&e, lk::P0, index::PRODIGAL_SORCERER).unwrap();
    let land_card = in_hand(&e, lk::P0, forest()).unwrap();

    // Land on top of library grants nothing.
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(land_card, ZoneLocation::Library(lk::P0), ZonePosition::Top, Cause::Effect)
        .unwrap();
    e.refresh_offer();
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    assert!(!legal.abilities.iter().any(|&(src, _)| src == borrower));

    // Creature on top of library grants its {T}: deal 1 damage ability.
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(sorc_card, ZoneLocation::Library(lk::P0), ZonePosition::Top, Cause::Effect)
        .unwrap();
    e.refresh_offer();
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    let (_, ab_idx) = legal
        .abilities
        .iter()
        .copied()
        .find(|&(src, _)| src == borrower)
        .expect("Skill Borrower gained Prodigal Sorcerer's tap ability");
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: borrower,
            ability_index: ab_idx,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[elf], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, borrower));
    assert!(in_graveyard(&e, lk::P1, llanowar_elves()).is_some());
}
