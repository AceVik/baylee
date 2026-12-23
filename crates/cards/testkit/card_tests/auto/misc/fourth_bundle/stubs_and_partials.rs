//! The stubs and the partly played cards the fourth bundle completes, each
//! played as it is printed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

/// The one spell on the stack.
#[track_caller]
fn spell_on_stack(e: &Game) -> ObjectId {
    let stack = e.state().zones.list(ZoneLocation::Stack);
    assert_eq!(stack.len(), 1, "one spell waits");
    stack[0]
}

/// Jilt (APC #27): "Kicker {1}{R}. Return target creature to its owner's hand.
/// If this spell was kicked, it deals 2 damage to another target creature."
#[test]
fn jilt_returns_one_and_kicked_burns_another() {
    for kicked in [false, true] {
        let theirs = [index::HILL_GIANT, index::GRIZZLY_BEARS];
        let mut e = lk::game_now(SEED, &[], &theirs, &[index::JILT], &[]);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let mana = [
            (ManaColor::Colorless, 2),
            (ManaColor::Blue, 1),
            (ManaColor::Red, 1),
        ];
        lk::float(&mut e, P0, &mana);
        cast_with_floating(&mut e, P0, index::JILT);
        let kind = if kicked {
            CastModeKind::Kicked
        } else {
            CastModeKind::Normal
        };
        let mode = choose_cast_kind(&e, kind);
        e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
        lk::aim(&mut e, &[giant], &[]);
        if kicked {
            lk::aim(&mut e, &[bears], &[]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, giant), Zone::Hand);
        let left = if kicked {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(lk::zone_of(&e, bears), left, "kicked: {kicked}");
    }
}

/// Longhorn Firebeast (TOR #103): "When this creature enters, any opponent may
/// have it deal 5 damage to them. If a player does, sacrifice this creature."
#[test]
fn longhorn_firebeast_stays_unless_an_opponent_takes_five() {
    for takes in [false, true] {
        let card = index::LONGHORN_FIREBEAST;
        let mut e = lk::game_now(SEED, &[], &[], &[card], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        cast_with_floating(&mut e, P0, card);
        assert_eq!(lk::until_asked(&mut e), P1);
        let beast = lk::obj(&e, P0, card);
        lk::yes_no(&mut e, takes);
        lk::settle(&mut e);
        let (life, home) = if takes {
            (15, Zone::Graveyard)
        } else {
            (20, Zone::Battlefield)
        };
        assert_eq!(lk::life(&e, P1), life);
        assert_eq!(lk::life(&e, P0), 20);
        assert_eq!(lk::zone_of(&e, beast), home);
    }
}

/// Meddle (ONS #92): "If target spell has only one target and that target is a
/// creature, change that spell's target to another creature."
#[test]
fn meddle_sends_a_spell_at_a_creature_to_another() {
    let bolt = index::LIGHTNING_BOLT;
    for at_creature in [true, false] {
        let theirs = [index::HILL_GIANT, index::GRIZZLY_BEARS];
        let mut e = lk::game_now(SEED, &[], &theirs, &[bolt, index::MEDDLE], &[]);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::Blue, 2)]);
        cast_with_floating(&mut e, P0, bolt);
        if at_creature {
            lk::aim(&mut e, &[giant], &[]);
        } else {
            lk::aim(&mut e, &[], &[P1]);
        }
        let spell = spell_on_stack(&e);
        cast_with_floating(&mut e, P0, index::MEDDLE);
        lk::aim(&mut e, &[spell], &[]);
        lk::resolve_with(&mut e, &[bears]);
        assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
        assert_eq!(lk::damage_on(&e, giant), 0);
        let (home, life) = if at_creature {
            (Zone::Graveyard, 20)
        } else {
            (Zone::Battlefield, 17)
        };
        assert_eq!(lk::zone_of(&e, bears), home);
        assert_eq!(lk::life(&e, P1), life);
    }
}

/// Quicksilver Dragon (ONS #109): "{U}: If target spell has only one target and
/// that target is this creature, change that spell's target to another
/// creature."
#[test]
fn quicksilver_dragon_turns_a_spell_away_from_itself_alone() {
    let (dragon, bolt) = (index::QUICKSILVER_DRAGON, index::LIGHTNING_BOLT);
    for at_dragon in [true, false] {
        let theirs = [index::HILL_GIANT, index::GRIZZLY_BEARS];
        let mut e = lk::game_now(SEED, &[dragon], &theirs, &[bolt], &[]);
        let own = lk::obj(&e, P0, dragon);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, bolt);
        lk::aim(&mut e, &[if at_dragon { own } else { giant }], &[]);
        let spell = spell_on_stack(&e);
        activate(&mut e, P0, dragon, 0);
        lk::aim(&mut e, &[spell], &[]);
        lk::resolve_with(&mut e, &[bears]);
        assert_eq!(lk::damage_on(&e, own), 0);
        let (first, second) = if at_dragon {
            (Zone::Battlefield, Zone::Graveyard)
        } else {
            (Zone::Graveyard, Zone::Battlefield)
        };
        assert_eq!(lk::zone_of(&e, giant), first);
        assert_eq!(lk::zone_of(&e, bears), second);
    }
}

/// Not Dead After All (WOE #101): "Until end of turn, target creature you
/// control gains 'When this creature dies, return it to the battlefield tapped
/// under its owner's control, then create a Wicked Role token attached to it.'
/// (Enchanted creature gets +1/+1. When this token is put into a graveyard,
/// each opponent loses 1 life.)"
#[test]
fn not_dead_after_all_brings_it_back_with_a_wicked_role() {
    let (card, bolt) = (index::NOT_DEAD_AFTER_ALL, index::LIGHTNING_BOLT);
    let mut e = lk::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &[card, bolt, bolt], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Red, 2)]);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::cast_at(&mut e, P0, card, &[bears], &[]);
    lk::cast_at(&mut e, P0, bolt, &[bears], &[]);
    let back = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    assert!(lk::tapped(&e, back));
    assert_eq!(pt(&e, back), (3, 3), "the Role is on it");
    assert_eq!(lk::life(&e, P1), 20);
    lk::cast_at(&mut e, P0, bolt, &[back], &[]);
    assert!(on_battlefield(&e, P0, index::GRIZZLY_BEARS).is_none());
    assert_eq!(lk::life(&e, P1), 19, "the Role went with it");
}

/// Truce (5ED #65): "Each player may draw up to two cards. For each card less
/// than two a player draws this way, that player gains 2 life."
#[test]
fn truce_gives_two_life_for_each_card_left() {
    for (mine, yours) in [(2, 0), (1, 2)] {
        let mut e = lk::game_now(SEED, &[], &[], &[index::TRUCE], &[]);
        lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
        cast_with_floating(&mut e, P0, index::TRUCE);
        for (seat, cards) in [(P0, mine), (P1, yours)] {
            pass_until(&mut e, |e| {
                matches!(e.pending(), Pending::ChooseNumber { .. })
            });
            let Pending::ChooseNumber {
                player, min, max, ..
            } = e.pending().clone()
            else {
                unreachable!()
            };
            assert_eq!((player, min, max), (seat, 0, 2));
            e.apply(seat, PlayerAction::ChooseNumber(cards)).unwrap();
        }
        lk::settle(&mut e);
        for (seat, cards) in [(P0, mine), (P1, yours)] {
            assert_eq!(lk::cards_in_hand(&e, seat), usize::try_from(cards).unwrap());
            let gained = 2 * (2 - i32::try_from(cards).unwrap());
            assert_eq!(lk::life(&e, seat), 20 + gained);
        }
    }
}

/// Grindstone (TMP #274): "{3}, {T}: Target player mills two cards. If two
/// cards that share a color were milled this way, repeat this process." Two
/// Bolts share red, so two more cards follow; a Forest has no color.
#[test]
fn grindstone_goes_on_while_the_two_share_a_color() {
    let bolt = index::LIGHTNING_BOLT;
    for (bolts, milled) in [(2, 4), (1, 2)] {
        let mut e = lk::game_now(SEED, &[index::GRINDSTONE], &[], &[], &[bolt; 2]);
        for _ in 0..bolts {
            lk::put_on_top(&mut e, P1, bolt);
        }
        lk::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
        lk::use_ability(&mut e, P0, index::GRINDSTONE, 0, &[], &[P1]);
        let graveyard = e.state().zones.list(ZoneLocation::Graveyard(P1));
        assert_eq!(graveyard.len(), milled, "{bolts} Bolts on top");
    }
}

/// Temper (STH #20): "Prevent the next X damage that would be dealt to target
/// creature this turn. For each 1 damage prevented this way, put a +1/+1
/// counter on that creature."
#[test]
fn temper_turns_prevented_damage_into_counters() {
    let (card, bolt) = (index::TEMPER, index::LIGHTNING_BOLT);
    let mut e = lk::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &[card, bolt], &[]);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let mana = [
        (ManaColor::Colorless, 3),
        (ManaColor::White, 1),
        (ManaColor::Red, 1),
    ];
    lk::float(&mut e, P0, &mana);
    lk::cast_modal(&mut e, P0, card, 0, 2, &[bears], &[]);
    assert_eq!(pt(&e, bears), (2, 2), "nothing is prevented yet");
    lk::cast_at(&mut e, P0, bolt, &[bears], &[]);
    assert_eq!(pt(&e, bears), (4, 4));
    assert_eq!(lk::damage_on(&e, bears), 1);
}
