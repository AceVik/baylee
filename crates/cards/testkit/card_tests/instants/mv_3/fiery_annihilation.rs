//! Fiery Annihilation: a creature and the Equipment on it, both exiled.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("d44f3724-17b7-48f0-885d-75292669f971")
}

/// "Fiery Annihilation deals 5 damage to target creature. Exile up to one
/// target Equipment attached to that creature. If that creature would die
/// this turn, exile it instead."
#[test]
fn the_equipment_must_be_on_that_creature() {
    let (bears, axe, helm) = (index::GRIZZLY_BEARS, index::BONESPLITTER, index::NO_DACHI);
    let mut e = kit::game_now(SEED, &[bears, axe, helm], &[], &[card()], &[]);
    let (mine, worn) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, axe));
    let loose = kit::obj(&e, P0, helm);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority, got {:?}", e.pending());
    };
    let (source, ability_index) = *legal.abilities.iter().find(|a| a.0 == worn).unwrap();
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
    kit::aim(&mut e, &[mine], &[]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(worn).unwrap().attached_to, Some(mine));

    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[mine], &[]);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("the Equipment, got {:?}", e.pending());
    };
    assert_eq!(options, [worn], "not the one that is attached to nothing");
    kit::aim(&mut e, &[worn], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Exile);
    assert_eq!(kit::zone_of(&e, worn), Zone::Exile);
    assert_eq!(kit::zone_of(&e, loose), Zone::Battlefield);
}
