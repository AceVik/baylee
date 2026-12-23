//! Ugin's Mastery: colorless creature spells manifest, and a big attack turns
//! one of them up.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("d6158860-ada8-4e39-8156-23dee2f68f79")
}

/// Manifests a Craw Wurm with a colorless creature spell, attacks with the
/// two `attackers`, and returns the Wurm.
#[track_caller]
fn attack_with(attackers: [CardIndex; 2]) -> (Engine<RegistryLookup>, ObjectId) {
    let (memnite, wurm) = (index::MEMNITE, index::CRAW_WURM);
    let board = [card(), attackers[0], attackers[1]];
    let mut e = kit::game_now(SEED, &board, &[], &[memnite, wurm], &[]);
    let hidden = kit::put_on_top(&mut e, P0, wurm);
    kit::cast_at(&mut e, P0, memnite, &[], &[]);
    assert_eq!(kit::zone_of(&e, hidden), Zone::Battlefield);
    assert_eq!(pt(&e, hidden), (2, 2), "face down");
    let army: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            e.state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| attackers.contains(&c.index)))
        })
        .collect();
    assert_eq!(army.len(), 2);
    assert!(!kit::attackers_offered(&mut e).contains(&hidden));
    let Pending::ChooseAttackers { defenders, .. } = e.pending().clone() else {
        unreachable!()
    };
    let attackers = army.into_iter().map(|a| (a, defenders[0])).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    (e, hidden)
}

/// "Whenever you cast a colorless creature spell, manifest the top card of
/// your library. Whenever you attack with creatures with total power 6 or
/// greater, you may turn a face-down creature you control face up."
#[test]
fn six_power_turns_the_manifested_creature_up() {
    let (mut e, hidden) = attack_with([index::HILL_GIANT, index::HILL_GIANT]);
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!((player, offer), (P0, vec![hidden]));
    kit::choose(&mut e, &[hidden]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, hidden), (6, 4), "for no mana");
}

/// Five power is not enough.
#[test]
fn five_power_leaves_it_face_down() {
    let (mut e, hidden) = attack_with([index::HILL_GIANT, index::GRIZZLY_BEARS]);
    kit::through_combat(&mut e);
    assert_eq!(pt(&e, hidden), (2, 2));
}
