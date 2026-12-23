//! Nick Fury, Agent of S.H.I.E.L.D. (MSH), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn nick_fury() -> CardIndex {
    card_index("62916107-14c0-4516-9fed-a032b1a80e5d")
}

const OTHER_FOUR: [(ManaColor, u32); 4] = [
    (ManaColor::Blue, 1),
    (ManaColor::Black, 1),
    (ManaColor::Red, 1),
    (ManaColor::Green, 1),
];

/// Nick on the battlefield since the game began; `cards` go on top of the
/// library, the last one uppermost.
fn with_library(cards: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId, Vec<ObjectId>) {
    let mut e = lk::game_now(SEED, &[nick_fury()], &[], cards, &[]);
    let placed = cards
        .iter()
        .map(|card| lk::put_on_top(&mut e, lk::P0, *card))
        .collect();
    let nick = lk::obj(&e, lk::P0, nick_fury());
    (e, nick, placed)
}

fn power_up(e: &mut Engine<RegistryLookup>, nick: ObjectId) {
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: nick,
            ability_index: 0,
        },
    )
    .expect("the power-up is offered");
}

/// Two counters, then a look at seven: a Hero, Equipment or Vehicle card may
/// enter, a double-faced one may be transformed, and the rest goes under the
/// library. The ability is there once.
#[test]
fn nick_fury_puts_a_double_faced_hero_in_and_may_transform_it() {
    let (mut e, nick, placed) = with_library(&[
        index::SMUGGLER_S_COPTER,
        index::KING_T_CHALLA,
        index::BONESPLITTER,
        index::GRIZZLY_BEARS,
    ]);
    let [copter, king, splitter, bears] = placed[..] else {
        panic!("four cards")
    };
    let below = lk::top_of(&e, lk::P0, 8)[7];
    lk::float(&mut e, lk::P0, &OTHER_FOUR);
    assert!(
        !lk::offered(&e, nick_fury(), lk::P0, 0),
        "he did not enter this turn: all five colours are owed"
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    power_up(&mut e, nick);

    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P0);
    assert_eq!(counters_on(&e, nick, CounterKind::P1P1), 2);
    assert_eq!(options.len(), 3);
    assert!([copter, king, splitter].iter().all(|c| options.contains(c)));
    assert!(!options.contains(&bears), "neither Hero nor artifact");
    lk::choose(&mut e, &[king]);
    assert_eq!(lk::until_asked(&mut e), lk::P0);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let entered = e.state().object(king).expect("the King");
    assert_eq!(entered.zone, Zone::Battlefield);
    assert_eq!(entered.face_index, 1, "transformed");
    assert_eq!(lk::top_of(&e, lk::P0, 1), [below], "seven were looked at");
    for card in [copter, splitter, bears] {
        assert_eq!(lk::zone_of(&e, card), Zone::Library);
    }
    assert_eq!(pt(&e, nick), (4, 3));

    lk::float(&mut e, lk::P0, &OTHER_FOUR);
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    assert!(
        !lk::offered(&e, nick_fury(), lk::P0, 0),
        "activate each power-up ability only once"
    );
}

/// "You may transform it": a player who does not keeps the front face.
#[test]
fn nick_fury_need_not_transform_the_card() {
    let (mut e, nick, placed) = with_library(&[index::KING_T_CHALLA]);
    lk::float(&mut e, lk::P0, &OTHER_FOUR);
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    power_up(&mut e, nick);
    lk::card_choice(&mut e);
    lk::choose(&mut e, &placed);
    lk::until_asked(&mut e);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    let king = e.state().object(placed[0]).expect("the King");
    assert_eq!((king.zone, king.face_index), (Zone::Battlefield, 0));
}

/// The turn he enters the ability costs his mana cost less, and a card with
/// one face is not asked about.
#[test]
fn nick_fury_costs_a_white_less_the_turn_he_enters() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[nick_fury(), index::SMUGGLER_S_COPTER],
        &[],
    );
    let copter = lk::put_on_top(&mut e, lk::P0, index::SMUGGLER_S_COPTER);
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, nick_fury(), &[], &[]);
    let nick = lk::obj(&e, lk::P0, nick_fury());
    lk::float(&mut e, lk::P0, &OTHER_FOUR);
    power_up(&mut e, nick);
    let (_, options) = lk::card_choice(&mut e);
    assert_eq!(options, [copter]);
    lk::choose(&mut e, &[copter]);
    assert!(
        !matches!(e.pending(), Pending::YesNo { .. }),
        "it has one face"
    );
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, copter), Zone::Battlefield);
    assert_eq!(counters_on(&e, nick, CounterKind::P1P1), 2);
}
