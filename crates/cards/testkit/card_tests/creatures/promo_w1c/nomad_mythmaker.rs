//! `cards/creatures/jud/nomad_mythmaker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn nomad_mythmaker() -> CardIndex {
    card_index("591ce7dc-8407-43ed-acfc-e3d8fd547125")
}

/// Nomad Mythmaker ({2}{W} 2/2 Human Nomad Cleric):
/// "{W}, {T}: Put target Aura card from a graveyard onto the battlefield under
/// your control attached to a creature you control."
#[test]
fn nomad_mythmaker_returns_opponent_graveyard_aura_attached_to_your_creature() {
    let mut e = lk::game(
        SEED,
        &[nomad_mythmaker(), grizzly_bears()],
        &[savannah_lions()],
        &[],
        &[index::HOLY_STRENGTH],
    );
    let mythmaker = lk::obj(&e, lk::P0, nomad_mythmaker());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let lions = lk::obj(&e, lk::P1, savannah_lions());
    let aura = hand_to_graveyard(&mut e, lk::P1, index::HOLY_STRENGTH);

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    activate(&mut e, lk::P0, nomad_mythmaker(), 0);

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Aura target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&aura));
    lk::aim(&mut e, &[aura], &[]);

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
        unreachable!("waited for NewHost choice");
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&bears));
    assert!(options.contains(&mythmaker));
    assert!(!options.contains(&lions));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(lk::tapped(&e, mythmaker));
    assert_eq!(lk::zone_of(&e, aura), Zone::Battlefield);
    assert_eq!(e.state().object(aura).unwrap().controller, lk::P0);
    assert_eq!(pt(&e, bears), (3, 4));
}

#[test]
fn nomad_mythmaker_leaves_land_aura_in_graveyard_when_no_valid_creature_host() {
    let mut e = lk::game(
        SEED,
        &[nomad_mythmaker(), forest()],
        &[],
        &[index::WILD_GROWTH],
        &[],
    );
    let wild = hand_to_graveyard(&mut e, lk::P0, index::WILD_GROWTH);

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    activate(&mut e, lk::P0, nomad_mythmaker(), 0);
    lk::aim(&mut e, &[wild], &[]);
    lk::settle(&mut e);

    assert_eq!(
        lk::zone_of(&e, wild),
        Zone::Graveyard,
        "Aura that cannot legally enchant a creature stays in the graveyard"
    );
}
