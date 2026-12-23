//! Diabolic Servitude, played: the servant and the bond end together, whichever goes first.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("e275cbfb-3d25-4189-84f0-3162eadc7d65")
}

fn bound() -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), gray_ogre(), index::MURDER, index::DISENCHANT],
        &[],
    );
    let ogre = kit::into_graveyard(&mut e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Black, 7), (ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    let bond = kit::obj(&e, P0, card());
    (e, ogre, bond)
}

#[test]
fn the_dead_servant_is_exiled_and_the_bond_returns_to_hand() {
    let (mut e, ogre, bond) = bound();
    kit::cast_at(&mut e, P0, index::MURDER, &[ogre], &[]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
    assert_eq!(kit::zone_of(&e, bond), Zone::Hand);
}

#[test]
fn a_broken_bond_exiles_the_servant() {
    let (mut e, ogre, bond) = bound();
    kit::cast_at(&mut e, P0, index::DISENCHANT, &[bond], &[]);
    assert_eq!(kit::zone_of(&e, bond), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
}
