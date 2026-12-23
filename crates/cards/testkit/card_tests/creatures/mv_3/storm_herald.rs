//! Storm Herald: Auras of the graveyard onto your creatures until your next
//! end step.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1692602a-0c44-485c-aadc-c9c70ed70ea8")
}

/// Storm Herald cast with Holy Strength and Unholy Strength in the graveyard,
/// both put onto the creatures named.
fn both_on(bears_board: &[CardIndex]) -> (Engine<RegistryLookup>, [ObjectId; 2]) {
    let (holy, unholy) = (index::HOLY_STRENGTH, index::UNHOLY_STRENGTH);
    let mut e = kit::game_now(
        SEED,
        bears_board,
        &[index::SERRA_ANGEL],
        &[card(), holy, unholy],
        &[],
    );
    let auras = [
        kit::into_graveyard(&mut e, P0, holy),
        kit::into_graveyard(&mut e, P0, unholy),
    ];
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, card());
    let (asked, offered) = kit::card_choice(&mut e);
    assert_eq!((asked, offered.len()), (P0, 2));
    kit::choose(&mut e, &auras);
    (e, auras)
}

/// "When this creature enters, return any number of Aura cards from your
/// graveyard to the battlefield attached to creatures you control. Exile those
/// Auras at the beginning of your next end step."
#[test]
fn each_aura_gets_a_creature_of_yours_until_the_end_step() {
    let bears = index::GRIZZLY_BEARS;
    let (mut e, auras) = both_on(&[bears]);
    let (mine, herald) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, card()));
    for host in [mine, herald] {
        let (_, mut hosts) = kit::card_choice(&mut e);
        hosts.sort_unstable();
        let mut yours = vec![mine, herald];
        yours.sort_unstable();
        assert_eq!(hosts, yours, "creatures you control");
        kit::choose(&mut e, &[host]);
    }
    kit::settle(&mut e);
    assert_eq!(e.state().object(auras[0]).unwrap().attached_to, Some(mine));
    assert_eq!(
        e.state().object(auras[1]).unwrap().attached_to,
        Some(herald)
    );
    assert_eq!(pt(&e, mine), (3, 4));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(
        auras
            .iter()
            .all(|aura| kit::zone_of(&e, *aura) == Zone::Exile)
    );
}

/// "If those Auras would leave the battlefield, exile them instead of putting
/// them anywhere else."
#[test]
fn an_aura_whose_creature_dies_is_exiled() {
    let bears = index::GRIZZLY_BEARS;
    let (mut e, auras) = both_on(&[bears]);
    let mine = kit::obj(&e, P0, bears);
    for _ in 0..2 {
        kit::card_choice(&mut e);
        kit::choose(&mut e, &[mine]);
    }
    kit::settle(&mut e);
    kill(&mut e, mine);
    assert!(
        auras
            .iter()
            .all(|aura| kit::zone_of(&e, *aura) == Zone::Exile)
    );
}
