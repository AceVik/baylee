//! `cards/creatures/promo_w3/skirk_volcanist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn skirk_volcanist() -> CardIndex {
    card_index("cbcf6924-3e97-4940-867a-3cedd4052c9f")
}

/// Skirk Volcanist ({3}{R} 3/1 Goblin):
/// "Morph—Sacrifice two Mountains."
/// "When this creature is turned face up, it deals 3 damage divided as you
/// choose among one, two, or three target creatures."
#[test]
fn skirk_volcanist_sacrifices_two_mountains_to_turn_face_up_and_divides_three_damage() {
    // Only one Mountain: cannot pay Morph—Sacrifice two Mountains.
    let mut e_one = lk::game(SEED, &[index::MOUNTAIN], &[], &[skirk_volcanist()], &[]);
    lk::float(&mut e_one, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e_one, lk::P0, skirk_volcanist());
    if matches!(e_one.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e_one, CastModeKind::Disguise);
        e_one.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e_one);
    assert!(!lk::offered(
        &e_one,
        skirk_volcanist(),
        lk::P0,
        baylee_engine::choice::TURN_FACE_UP
    ));

    // With two Mountains: sacrifice both, then divide 3 damage (2 to Bear, 1 to Elf).
    let mut e = lk::game(
        SEED,
        &[index::MOUNTAIN, index::MOUNTAIN],
        &[grizzly_bears(), llanowar_elves()],
        &[skirk_volcanist()],
        &[],
    );
    let mountains: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            e.state().object(id).is_some_and(|o| {
                o.controller == lk::P0 && o.card.is_some_and(|c| c.index == index::MOUNTAIN)
            })
        })
        .collect();
    assert_eq!(mountains.len(), 2);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, skirk_volcanist());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let volc = lk::obj(&e, lk::P0, skirk_volcanist());
    assert!(
        e.state()
            .object(volc)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );

    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: volc,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    for m in &mountains {
        let Pending::ChooseCards { player, .. } = e.pending().clone() else {
            panic!("expected Mountain sacrifice prompt, got {:?}", e.pending());
        };
        e.apply(player, PlayerAction::ChooseObjects { objects: vec![*m] })
            .unwrap();
    }

    // TurnedFaceUp trigger asks for 1..=3 targets, then damage division.
    assert!(matches!(e.pending(), Pending::ChooseTargets { .. }));
    lk::aim(&mut e, &[opp_bear, opp_elf], &[]);
    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!("expected damage division prompt, got {:?}", e.pending());
    };
    assert_eq!((min, max), (1, 2));
    e.apply(player, PlayerAction::ChooseNumber(2)).unwrap();
    lk::settle(&mut e);

    assert_eq!(pt(&e, volc), (3, 1));
    assert_eq!(lk::zone_of(&e, mountains[0]), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, mountains[1]), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, opp_bear),
        Zone::Graveyard,
        "2 damage killed 2/2 Grizzly Bears"
    );
    assert_eq!(
        lk::zone_of(&e, opp_elf),
        Zone::Graveyard,
        "1 remaining damage killed 1/1 Llanowar Elves"
    );
}
