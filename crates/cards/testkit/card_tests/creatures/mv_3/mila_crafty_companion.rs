//! Mila and Lukka, played: the fox guards the planeswalkers, the bonder trades beasts.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ee524e82-35c4-4cae-b65e-3e147eac2927")
}

#[test]
fn an_attack_on_a_planeswalker_strengthens_all_of_yours() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[gray_ogre(), grizzly_bears()],
        &[index::JACE_BELEREN, index::BATTLEGROWTH],
        &[lightning_bolt()],
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, index::JACE_BELEREN, &[], &[]);
    let jace = kit::obj(&e, P0, index::JACE_BELEREN);
    let mila = kit::obj(&e, P0, card());
    let [ogre, bears] = [gray_ogre(), grizzly_bears()].map(|c| kit::obj(&e, P1, c));
    let loyalty = baylee_cards_dsl::CounterKind::Loyalty;
    let start = counters_on(&e, jace, loyalty);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (ogre, Defender::Planeswalker(jace)),
                (bears, Defender::Planeswalker(jace)),
            ],
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(
        counters_on(&e, jace, loyalty),
        start + 1,
        "once for the attack"
    );
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
    });
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    let hand = kit::cards_in_hand(&e, P0);
    cast_with_floating(&mut e, P1, lightning_bolt());
    kit::aim(&mut e, &[mila], &[]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 1);
}

fn lukka(hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut cards = vec![card()];
    cards.extend_from_slice(hand);
    let mut e = kit::game_now(SEED, &[], &[], &cards, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    let id = in_hand(&e, P0, card()).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let mode = choose_cast_kind(&e, baylee_engine::choice::CastModeKind::Face(1));
        e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
    }
    kit::settle(&mut e);
    e
}

#[test]
fn a_creature_discarded_is_worth_two_cards_and_any_other_one() {
    for (thrown, drawn) in [(gray_ogre(), 2), (lightning_bolt(), 1)] {
        let mut e = lukka(&[thrown]);
        let id = in_hand(&e, P0, thrown).unwrap();
        activate(&mut e, P0, card(), 0);
        assert_eq!(kit::until_asked(&mut e), P0);
        kit::yes_no(&mut e, true);
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            kit::choose(&mut e, &[id]);
        }
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P0), drawn);
    }
}

#[test]
fn the_creature_returned_has_haste_and_is_exiled_at_your_next_upkeep() {
    let mut e = lukka(&[gray_ogre()]);
    let ogre = kit::into_graveyard(&mut e, P0, gray_ogre());
    activate(&mut e, P0, card(), 1);
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    assert!(keywords(&e, ogre).contains(baylee_cards_dsl::KeywordSet::HASTE));
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!(
        kit::zone_of(&e, ogre),
        Zone::Battlefield,
        "your next upkeep, not theirs"
    );
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
}
