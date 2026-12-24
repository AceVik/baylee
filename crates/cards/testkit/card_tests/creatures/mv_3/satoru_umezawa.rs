//! Satoru Umezawa, played: any creature card in hand sneaks in, and the first time each turn shows three cards.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ed1d21ba-ddfe-4f82-9e37-93f9e2c7ba33")
}

#[test]
fn a_wurm_comes_in_by_ninjutsu_and_the_first_one_looks_at_three_cards() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre(), grizzly_bears()],
        &[],
        &[craw_wurm(), index::CENTAUR_COURSER, lightning_bolt()],
        &[],
    );
    let [ogre, bears] = [gray_ogre(), grizzly_bears()].map(|c| kit::obj(&e, P0, c));
    let [wurm, courser, bolt] = [craw_wurm(), index::CENTAUR_COURSER, lightning_bolt()]
        .map(|c| in_hand(&e, P0, c).unwrap());
    kit::attack(&mut e, &[ogre, bears]);
    kit::block(&mut e, &[]);
    let price = [
        (ManaColor::Colorless, 2),
        (ManaColor::Blue, 1),
        (ManaColor::Black, 1),
    ];
    kit::float(&mut e, P0, &price);
    assert!(sneak(&e, bolt).is_none(), "creature cards only");
    let looked = kit::top_of(&e, P0, 3);
    activate_as(&mut e, wurm);
    kit::choose(&mut e, &[ogre]);
    let (who, offered) = kit::card_choice(&mut e);
    assert_eq!((who, offered.len()), (P0, 3));
    kit::choose(&mut e, &[looked[1]]);
    kit::arrange(&mut e, &[looked[0], looked[2]]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, looked[1]), Zone::Hand);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Hand);
    assert!(kit::tapped(&e, wurm), "tapped and attacking");
    let hand = kit::cards_in_hand(&e, P0);
    kit::float(&mut e, P0, &price);
    activate_as(&mut e, courser);
    kit::choose(&mut e, &[bears]);
    kit::settle(&mut e);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        hand,
        "Bears for Courser: no second look this turn"
    );
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(kit::life(&e, P1), 11, "six and three");
}

/// The ninjutsu ability offered for this card in hand.
fn sneak(e: &Engine<RegistryLookup>, card: ObjectId) -> Option<(ObjectId, u32)> {
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending())
    };
    legal.abilities.iter().copied().find(|(id, _)| *id == card)
}

#[track_caller]
fn activate_as(e: &mut Engine<RegistryLookup>, card: ObjectId) {
    let (source, ability_index) =
        sneak(e, card).unwrap_or_else(|| panic!("ninjutsu is offered: {:?}", e.pending()));
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
}
