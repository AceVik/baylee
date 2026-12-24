//! Spider-Punk: riot for the Spiders, and no word against a spell.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const PUNK: CardIndex = index::SPIDER_PUNK;
const SPIDER: CardIndex = index::GIANT_SPIDER;

/// Answers riot with the counter as `card` arrives; `None` if nothing asked.
fn riot(card: CardIndex, board: &[CardIndex]) -> Option<u16> {
    let mut e = kit::game_now(SEED, board, &[], &[card], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4), (ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, card);
    pass_until(&mut e, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || e.state().zones.stack_is_empty()
    });
    let asked = !matches!(e.pending(), Pending::Priority { .. });
    if asked {
        kit::drive(&mut e, &[], true, 0);
    }
    let arrived = e.state().object(kit::obj(&e, P0, card)).unwrap();
    let grown = arrived.counters.get(CounterKind::P1P1);
    let haste = arrived
        .characteristics()
        .keywords
        .contains(KeywordSet::HASTE);
    asked.then(|| {
        assert!(haste != (grown == 1), "one of the two");
        grown
    })
}

/// "Riot", and "other Spiders you control have riot" (CR 702.136a).
#[test]
fn spiders_riot() {
    assert!(riot(PUNK, &[]).is_some());
    assert!(riot(SPIDER, &[PUNK]).is_some());
    assert!(riot(index::GRIZZLY_BEARS, &[PUNK]).is_none());
    assert!(riot(SPIDER, &[]).is_none());
}

/// "Spells and abilities can't be countered": of either player. Each counter
/// resolves and does nothing.
#[test]
fn nothing_is_countered() {
    for punk in [false, true] {
        let board: &[CardIndex] = if punk { &[PUNK] } else { &[] };
        let stifle = index::STIFLE;
        let visionary = index::ELVISH_VISIONARY;
        let cancel = index::CANCEL;
        let mut e = kit::game_now(SEED, board, &[], &[visionary], &[cancel, stifle]);
        kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        let spell = in_hand(&e, P0, visionary).unwrap();
        cast_with_floating(&mut e, P0, visionary);
        let theirs = |e: &Engine<RegistryLookup>| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1);
        if punk {
            pass_until(&mut e, theirs);
            kit::float(&mut e, P1, &[(ManaColor::Blue, 3)]);
            cast_with_floating(&mut e, P1, cancel);
            kit::aim(&mut e, &[spell], &[]);
        }
        pass_until(&mut e, |e| {
            kit::zone_of(e, spell) != Zone::Stack && !e.state().zones.stack_is_empty()
        });
        assert_eq!(kit::zone_of(&e, spell), Zone::Battlefield);
        pass_until(&mut e, theirs);
        let trigger = e.state().zones.list(ZoneLocation::Stack)[0];
        kit::float(&mut e, P1, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P1, stifle);
        kit::aim(&mut e, &[trigger], &[]);
        let before = kit::cards_in_hand(&e, P0);
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P0) - before, usize::from(punk));
    }
}

/// "Damage can't be prevented."
#[test]
fn no_shield_helps() {
    for (board, damage) in [(&[][..], 0), (&[PUNK][..], 2)] {
        let ogre = gray_ogre();
        let mut e = kit::game_now(
            SEED,
            &[board, &[ogre]].concat(),
            &[],
            &[],
            &[index::HOLY_DAY],
        );
        let attacker = kit::obj(&e, P0, ogre);
        kit::attackers_offered(&mut e);
        let attackers = vec![(attacker, Defender::Player(P1))];
        e.apply(P0, PlayerAction::DeclareAttackers { attackers })
            .unwrap();
        pass_until(
            &mut e,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
        );
        kit::float(&mut e, P1, &[(ManaColor::White, 1)]);
        cast_with_floating(&mut e, P1, index::HOLY_DAY);
        kit::next_main(&mut e, P0);
        assert_eq!(20 - kit::life(&e, P1), damage);
    }
}
