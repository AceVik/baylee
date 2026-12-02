//! `cards/creatures/promo_w2a/walking_desecration.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes::creature;

fn walking_desecration() -> CardIndex {
    card_index("dab6de91-29c1-4bbc-987f-b0e613999d7f")
}

/// Walking Desecration ({2}{B} 1/1 Zombie):
/// "{B}, {T}: Creatures of the creature type of your choice attack this turn if
/// able."
#[test]
fn walking_desecration_forces_creatures_of_chosen_type_to_attack() {
    let mut e = lk::game(
        SEED,
        &[walking_desecration()],
        &[llanowar_elves(), grizzly_bears()],
        &[],
        &[],
    );
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    activate(&mut e, lk::P0, walking_desecration(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseSubtype(creature::ELF))
        .unwrap();
    lk::settle(&mut e);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers { required, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(
        required.contains(&opp_elf),
        "chosen creature type Elf must attack if able"
    );
    assert!(
        !required.contains(&opp_bear),
        "Bear does not match chosen type Elf"
    );
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "declaring no attackers violates Walking Desecration's requirement"
    );
    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(opp_elf, Defender::Player(lk::P0))],
        },
    )
    .expect("declaring the required Elf is legal");
}
