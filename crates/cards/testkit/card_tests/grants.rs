//! Play through the choice or change of zone a ruling depends on.
use super::legends_kit::{self as lk, P0, P1};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};

pub fn equip(card: CardIndex) {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::SOL_RING, index::GRIZZLY_BEARS],
            &[],
            &[],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let ring = lk::obj(&e, P0, index::SOL_RING);
        let Pending::Priority { legal, .. } = e.pending() else {
            panic!("expected priority")
        };
        let slot = legal
            .abilities
            .iter()
            .find_map(|&(id, ai)| (id == ring && ai != 0).then_some(ai));
        if revision < 9 {
            assert!(slot.is_none());
            continue;
        }
        let slot = slot.expect("a granted equip ability");
        lk::use_ability(&mut e, P0, index::SOL_RING, slot, &[bear], &[]);
        assert_eq!(pt(&e, bear), (3, 2));
    }
}

pub fn improvise(card: CardIndex) {
    let mut e = lk::game_now(
        SEED,
        &[card, index::ORNITHOPTER],
        &[],
        &[index::SOL_RING],
        &[],
    );
    let artifact = lk::obj(&e, P0, index::ORNITHOPTER);
    assert!(lk::castable(&e, P0, index::SOL_RING));
    cast_with_floating(&mut e, P0, index::SOL_RING);
    lk::aim(&mut e, &[artifact], &[]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, artifact));
    assert!(on_battlefield(&e, P0, index::SOL_RING).is_some());
}

pub fn prevention(card: CardIndex) {
    let mut e = lk::game_now(SEED, &[index::MOGG_FANATIC], &[card], &[], &[]);
    let victim = lk::obj(&e, P1, card);
    lk::use_ability(&mut e, P0, index::MOGG_FANATIC, 0, &[victim], &[]);
    assert!(in_graveyard(&e, P0, index::MOGG_FANATIC).is_some());
    assert_eq!(lk::damage_on(&e, victim), 0);
}

pub fn parley(card: CardIndex) {
    let mut e = lk::game_now(SEED, &[card], &[], &[index::MEMNITE], &[]);
    lk::put_on_top(&mut e, P0, index::MEMNITE);
    let before = lk::cards_in_hand(&e, P1);
    activate(&mut e, P0, card, 0);
    // Drawing moves cards from a library, so this uses the stack
    // even though it produces mana (CR 605.1a).
    assert!(!stack_is_empty(&e));
    assert_eq!(lk::cards_in_hand(&e, P1), before);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P0), 21);
    assert_eq!(lk::cards_in_hand(&e, P1), before + 1);
}

pub fn behold(card: CardIndex) {
    for count in [1, 3] {
        let mut hand = vec![index::AIR_ELEMENTAL; count];
        hand.push(card);
        let mut e = lk::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &hand, &[]);
        let spell = hand_to_graveyard(&mut e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        let Pending::Priority { legal, .. } = e.pending() else {
            panic!("expected priority")
        };
        assert_eq!(legal.castable.contains(&spell), count == 3);
    }
}

pub fn bottom(card: CardIndex) {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::MOGG_FANATIC],
            &[],
            &[index::DOOM_BLADE],
            &[],
        );
        let top = lk::put_on_top(&mut e, P0, index::DOOM_BLADE);
        lk::use_ability(&mut e, P0, index::MOGG_FANATIC, 0, &[], &[P1]);
        pass_until(&mut e, |e| !stack_is_empty(e));
        lk::go_on(&mut e);
        if revision < 9 {
            assert!(stack_is_empty(&e));
            assert_eq!(lk::top_of(&e, P0, 1), vec![top]);
            continue;
        }
        assert!(matches!(e.pending(),Pending::ChooseCards{options,..} if options.contains(&top)));
        lk::choose(&mut e, &[top]);
        lk::settle(&mut e);
        assert_eq!(e.state().zones.list(ZoneLocation::Library(P0))[0], top);
    }
}

pub fn graveyard(card: CardIndex) {
    let mut e = lk::game_now(
        SEED,
        &[card],
        &[],
        &[index::THOUGHT_SCOUR, index::MEMNITE, index::FOREST],
        &[],
    );
    let spell = lk::put_on_top(&mut e, P0, index::MEMNITE);
    let land = lk::put_on_top(&mut e, P0, index::FOREST);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, P0, index::THOUGHT_SCOUR, &[], &[P0]);
    assert!(matches!(e.pending(),Pending::Priority{legal,..} if legal.castable.contains(&spell)));
    e.apply(P0, PlayerAction::PlayLand { card: land }).unwrap();
    assert!(matches!(e.pending(),Pending::Priority{legal,..} if !legal.castable.contains(&spell)));
}

pub fn sneak(card: CardIndex) {
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[card, index::MEMNITE],
        &[],
    );
    let dead = hand_to_graveyard(&mut e, P0, index::MEMNITE);
    let attacker = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::attack(&mut e, &[attacker]);
    lk::block(&mut e, &[]);
    lk::float(&mut e, P0, &[(ManaColor::White, 3), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card);
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let mode = choose_cast_kind(&e, CastModeKind::Sneak);
        e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
    }
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        lk::choose(&mut e, &[attacker]);
    }
    lk::settle(&mut e);
    let source = lk::obj(&e, P0, card);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[dead], &[]);
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            source,
            ZoneLocation::Exile(P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, dead), Zone::Battlefield);
}

/// CR 401.4. The player chooses which card goes to the bottom next.
pub fn ripple(card: CardIndex, object: bool, player: bool) {
    for reverse in [false, true] {
        let mut e = lk::game_now(
            SEED,
            &[index::GRIZZLY_BEARS],
            &[],
            &[card],
            &[index::MEMNITE],
        );
        let target = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let mut four = lk::top_of(&e, P0, 4);
        lk::float(
            &mut e,
            P0,
            &[
                (ManaColor::White, 4),
                (ManaColor::Black, 4),
                (ManaColor::Blue, 4),
            ],
        );
        cast_with_floating(&mut e, P0, card);
        if object {
            lk::aim(&mut e, &[target], &[]);
        }
        if player {
            lk::aim_player(&mut e, P1);
        }
        lk::go_on(&mut e);
        lk::may(&mut e, P0, true);
        if reverse {
            four.reverse();
        }
        for &id in &four[..3] {
            assert!(matches!(
                e.pending(),
                Pending::ChooseCards {
                    player: P0,
                    prompt: ChoicePrompt::PutOnBottom,
                    ..
                }
            ));
            lk::choose(&mut e, &[id]);
        }
        four.reverse();
        assert_eq!(&e.state().zones.list(ZoneLocation::Library(P0))[..4], four);
    }
}

pub fn copy_again(card: CardIndex) {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card, index::GRIZZLY_BEARS], &[], &[], &[]);
        let source = lk::obj(&e, P0, card);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        e.dev_state_mut(P0)
            .unwrap()
            .change_player_counters(P0, CounterKind::Energy, 2);
        e.refresh_offer();
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::may(&mut e, P0, true);
        if matches!(e.pending(), Pending::ChooseNumber { .. }) {
            e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
            lk::go_on(&mut e);
        }
        lk::aim(&mut e, &[bear], &[]);
        lk::settle(&mut e);
        assert_eq!(pt(&e, source), (2, 2));
        lk::attack(&mut e, &[source]);
        lk::block(&mut e, &[]);
        lk::next_main(&mut e, P0);
        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::YesNo { .. } | Pending::ChooseAttackers { .. }
            )
        });
        assert_eq!(
            matches!(e.pending(), Pending::YesNo { player: P0, .. }),
            revision >= 9
        );
    }
}

pub fn emblem(card: CardIndex) {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS, index::MEMNITE],
            &[],
            &[card],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        lk::cast_at(&mut e, P0, card, &[], &[]);
        let walker = lk::obj(&e, P0, card);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let other = lk::obj(&e, P0, index::MEMNITE);
        assert!(e.dev_state_mut(P0).unwrap().transform(
            walker,
            baylee_cards::by_index(card).unwrap(),
            1
        ));
        lk::set_counters(&mut e, walker, CounterKind::Loyalty, 7);
        activate(&mut e, P0, card, 3);
        lk::go_on(&mut e);
        e.apply(
            P0,
            PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::BEAR),
        )
        .unwrap();
        lk::settle(&mut e);
        if revision < 9 {
            assert_eq!(pt(&e, bear), (2, 2));
            continue;
        }
        assert_eq!(pt(&e, bear), (5, 5));
        assert!(keywords(&e, bear).contains(KeywordSet::VIGILANCE.union(KeywordSet::HEXPROOF)));
        assert_eq!(pt(&e, other), (1, 1));
    }
}
