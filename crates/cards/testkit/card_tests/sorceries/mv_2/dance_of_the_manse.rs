//! Dance of the Manse, played: X counts the guests and caps their price; six wakes them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("fdfac093-a5c0-47b4-9052-e0af517d83cf")
}

fn dance(x: u32, guests: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>, Vec<ObjectId>) {
    let mut hand = guests.to_vec();
    hand.push(card());
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let dead: Vec<ObjectId> = guests
        .iter()
        .map(|g| kit::into_graveyard(&mut e, P0, *g))
        .collect();
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, x),
        ],
    );
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(P0, PlayerAction::ChooseNumber(x)).unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("the guests, got {:?}", e.pending())
    };
    (e, dead, options)
}

#[test]
fn a_small_dance_only_brings_them_back() {
    let guests = [
        index::SOL_RING,
        gray_ogre(),
        index::HOWLING_MINE,
        index::HOLY_STRENGTH,
    ];
    let (mut e, dead, options) = dance(1, &guests);
    assert_eq!(
        options,
        vec![dead[0]],
        "no creature, nothing above one, no Aura"
    );
    kit::aim(&mut e, &[dead[0]], &[]);
    kit::settle(&mut e);
    let ring = kit::obj(&e, P0, index::SOL_RING);
    assert!(
        !e.state()
            .object(ring)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE)
    );
}

#[test]
fn from_six_on_the_guests_are_four_four_creatures() {
    let (mut e, dead, _) = dance(6, &[index::SOL_RING, index::HOWLING_MINE]);
    kit::aim(&mut e, &dead, &[]);
    kit::settle(&mut e);
    for guest in [index::SOL_RING, index::HOWLING_MINE] {
        let id = kit::obj(&e, P0, guest);
        let types = e.state().object(id).unwrap().characteristics().types;
        assert!(types.contains(TypeSet::CREATURE.union(TypeSet::ARTIFACT)));
        assert_eq!(pt(&e, id), (4, 4));
    }
}
