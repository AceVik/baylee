//! Sedge Sliver: every Sliver with a Swamp behind it is bigger, and all regenerate.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const SEDGE: CardIndex = index::SEDGE_SLIVER;
const METALLIC: CardIndex = index::METALLIC_SLIVER;

/// "All Sliver creatures have "This creature gets +1/+1 as long as you control
/// a Swamp."": the you is each Sliver's own controller.
#[test]
fn each_sliver_asks_its_own_controller_for_a_swamp() {
    for (mine, theirs, sizes) in [
        (index::SWAMP, index::FOREST, [(3, 3), (1, 1)]),
        (index::FOREST, index::SWAMP, [(2, 2), (2, 2)]),
    ] {
        let e = kit::game_now(SEED, &[SEDGE, mine], &[METALLIC, theirs], &[], &[]);
        let slivers = [kit::obj(&e, P0, SEDGE), kit::obj(&e, P1, METALLIC)];
        assert_eq!(slivers.map(|s| pt(&e, s)), sizes);
    }
}

/// "All Slivers have "{B}: Regenerate this permanent.""
#[test]
fn a_sliver_regenerates_for_black_mana() {
    let mut e = kit::game_now(SEED, &[SEDGE, METALLIC], &[], &[index::MURDER; 2], &[]);
    let slivers = [kit::obj(&e, P0, SEDGE), kit::obj(&e, P0, METALLIC)];
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    let (source, ability_index) = legal
        .abilities
        .iter()
        .copied()
        .find(|(s, _)| *s == slivers[1])
        .expect("it was given the ability");
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
    kit::settle(&mut e);
    for sliver in [slivers[1], slivers[0]] {
        kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        kit::cast_at(&mut e, P0, index::MURDER, &[sliver], &[]);
    }
    assert_eq!(
        slivers.map(|s| kit::zone_of(&e, s)),
        [Zone::Graveyard, Zone::Battlefield]
    );
    assert!(kit::tapped(&e, slivers[1]));
}
