//! Baron Helmut Zemo: a price counted in mana symbols, and copies of what paid it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const ZEMO: CardIndex = index::BARON_HELMUT_ZEMO;
/// Eighteen black symbols on six cards, and a green card beside them.
const BURIED: [CardIndex; 7] = [
    index::GRISELBRAND,
    index::INVOKE_DESPAIR,
    index::DREAD_SHADE,
    index::DARK_PROPHECY,
    index::GRAVE_PACT,
    index::WALKING_CORPSE,
    index::GRIZZLY_BEARS,
];

/// Zemo on the battlefield with `buried` in the graveyard, and those cards.
fn buried(cards: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut e = kit::game_now(SEED, &[ZEMO], &[], cards, &[]);
    let ids = cards
        .iter()
        .map(|&card| kit::into_graveyard(&mut e, P0, card))
        .collect();
    (e, ids)
}

/// Attacks with Zemo and comes to the main phase after it.
fn attacked(e: &mut Engine<RegistryLookup>) {
    let zemo = kit::obj(e, P0, ZEMO);
    kit::attackers_offered(e);
    let attackers = vec![(zemo, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    pass_until(e, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
}

/// What the open question offers, and how many cards it wants at least.
fn asked(e: &Engine<RegistryLookup>) -> (Vec<ObjectId>, u8) {
    let Pending::ChooseCards {
        player,
        options,
        min,
        prompt,
        ..
    } = e.pending().clone()
    else {
        panic!("the price was expected, got {:?}", e.pending());
    };
    assert_eq!((player, prompt), (P0, ChoicePrompt::CostExile));
    (options, min)
}

/// "Whenever you cast a black spell from your hand, Baron Helmut Zemo
/// connives."
#[test]
fn he_connives_for_a_black_spell() {
    for (card, black) in [(index::WALKING_CORPSE, true), (index::GRIZZLY_BEARS, false)] {
        let mut e = kit::game_now(SEED, &[ZEMO], &[], &[card, index::SHOCK], &[]);
        let discarded = in_hand(&e, P0, index::SHOCK).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Green, 1)]);
        cast_with_floating(&mut e, P0, card);
        if black {
            let (player, _) = kit::card_choice(&mut e);
            assert_eq!(player, P0);
            kit::choose(&mut e, &[discarded]);
        }
        kit::settle(&mut e);
        let zemo = e.state().object(kit::obj(&e, P0, ZEMO)).unwrap();
        assert_eq!(zemo.counters.get(CounterKind::P1P1), u16::from(black));
        assert_eq!(kit::cards_in_hand(&e, P0), 1);
    }
}

/// "Activate only if this creature attacked this turn and only once each
/// turn", and only with fifteen symbols to pay with.
#[test]
fn he_boasts_once_after_an_attack() {
    let (mut e, ids) = buried(&BURIED);
    assert!(!kit::offered(&e, ZEMO, P0, 1), "he has not attacked");
    attacked(&mut e);
    activate(&mut e, P0, ZEMO, 1);
    kit::choose(&mut e, &ids[..5]);
    kit::drive(&mut e, &[], false, 0);
    kit::resolve_with(&mut e, &[]);
    assert!(!kit::offered(&e, ZEMO, P0, 1), "once each turn");

    let fourteen = &BURIED[..4];
    let (mut e, _) = buried(fourteen);
    attacked(&mut e);
    assert!(
        !kit::offered(&e, ZEMO, P0, 1),
        "four, four, three and three"
    );
}

/// The green card is not offered; five cards are the fewest that can do. An
/// answer with too few symbols is kept and the rest asked for, and one with
/// more than fifteen is taken as it is.
#[test]
fn the_price_is_counted_in_symbols() {
    let (mut e, ids) = buried(&BURIED);
    attacked(&mut e);
    activate(&mut e, P0, ZEMO, 1);
    let (options, min) = asked(&e);
    assert_eq!((options.len(), min), (6, 5));
    assert!(!options.contains(&ids[6]), "it is green");
    kit::choose(&mut e, &ids[1..6]);
    assert_eq!(asked(&e), (vec![ids[0]], 1), "fourteen is not enough");
    kit::choose(&mut e, &ids[..1]);
    for id in &ids[..6] {
        assert_eq!(kit::zone_of(&e, *id), Zone::Exile, "all six of them");
    }
    assert_eq!(kit::zone_of(&e, ids[6]), Zone::Graveyard);
}

/// "Copy those exiled cards. You may cast up to three of the copies without
/// paying their mana costs."
#[test]
fn three_of_the_copies_are_cast() {
    let (mut e, ids) = buried(&BURIED);
    let elsewhere = ids[5];
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            elsewhere,
            ZoneLocation::Exile(P0),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .unwrap();
    e.refresh_offer();
    attacked(&mut e);
    activate(&mut e, P0, ZEMO, 1);
    kit::choose(&mut e, &ids[..5]);
    let (_, copies) = kit::card_choice(&mut e);
    assert!(!copies.contains(&elsewhere), "exiled by something else");
    assert_eq!(copies.len(), 5);
    kit::resolve_with(&mut e, &[ids[0], ids[2], ids[3], ids[4]]);
    let mut cast: Vec<String> = tokens_of(&e, P0)
        .into_iter()
        .map(|id| name_value_colors(&e, id).0)
        .collect();
    cast.sort();
    let three = ["Dark Prophecy", "Dread Shade", "Griselbrand"];
    assert_eq!(cast, three, "three of the four that were named");
    for id in &ids[..5] {
        assert_eq!(kit::zone_of(&e, *id), Zone::Exile, "the cards stay there");
    }
    let zemo = e.state().object(kit::obj(&e, P0, ZEMO)).unwrap();
    assert_eq!(
        zemo.counters.get(CounterKind::P1P1),
        0,
        "none of them came from the hand"
    );
}
