//! Reiterating Bolt: replicated for {E}{E}{E} each time.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("371da0d8-3845-458e-9b0a-6477017b890e")
}

/// "Replicate—Pay {E}{E}{E}": seven energy are two copies and one left.
#[test]
fn six_energy_make_two_copies() {
    let foes = [index::GRIZZLY_BEARS, index::HILL_GIANT, gray_ogre()];
    let mut e = kit::game_now(SEED, &[], &foes, &[card()], &[]);
    let ids: Vec<_> = foes.iter().map(|&c| kit::obj(&e, P1, c)).collect();
    e.dev_state_mut(P0).unwrap().players[0].energy = 7;
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    let (asked, _, count) = pay::number(&e);
    assert_eq!((asked, count), (P0, (0, 2)));
    pay::say(&mut e, 2);
    kit::aim(&mut e, &[ids[0]], &[]);
    pay::is_cast(&e, P0, spell);
    assert_eq!(e.state().players[0].energy, 1, "paid with the mana");
    for target in &ids[1..] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        kit::aim(&mut e, &[*target], &[]);
    }
    kit::settle(&mut e);
    assert!(
        ids.iter()
            .all(|&id| kit::zone_of(&e, id) == Zone::Graveyard)
    );
}

/// With two energy it cannot be replicated and nothing is asked.
#[test]
fn two_energy_replicate_nothing() {
    let mut e = kit::game_now(SEED, &[], &[index::GRIZZLY_BEARS], &[card()], &[]);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    e.dev_state_mut(P0).unwrap().players[0].energy = 2;
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(e.state().players[0].energy, 2);
}
