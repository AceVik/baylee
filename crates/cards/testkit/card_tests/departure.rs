//! Test a source before and after it leaves in response (CR 608.2h).
use super::legends_kit::{self as lk, P0, P1};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use baylee_engine::{
    event::{Cause, GameEvent},
    zone::ZonePosition,
};

fn leave(e: &mut Engine<RegistryLookup>, id: ObjectId, back: bool) {
    let state = e.dev_state_mut(P0).unwrap();
    state
        .move_object(
            id,
            ZoneLocation::Exile(P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    if back {
        state
            .move_object(
                id,
                ZoneLocation::Battlefield,
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        state.set_tapped(id, true);
    }
    e.refresh_offer();
}

fn depart_and_resolve(e: &mut Engine<RegistryLookup>, source: ObjectId, back: bool, revision: u16) {
    let trigger = *e
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("ability waiting");
    assert_eq!(
        e.state().object(trigger).unwrap().ability.unwrap().source,
        source
    );
    leave(e, source, back);
    pass_until(e, |e| {
        e.journal().entries().iter().any(|entry| matches!(entry.event,
        GameEvent::StackObjectResolved {object} | GameEvent::StackObjectDidNotResolve {object} if object == trigger))
    });
    let resolved = e.journal().entries().iter().any(|entry| {
        matches!(entry.event,
        GameEvent::StackObjectResolved {object} if object == trigger)
    });
    assert_eq!(
        resolved,
        revision >= 9,
        "returned = {back}, revision {revision}"
    );
}

#[derive(Clone, Copy)]
pub enum When {
    Draw,
    Entry,
    End,
    Combat,
}

pub fn untapped(card: CardIndex, when: When) {
    for (revision, back) in [(8, false), (RULES_REVISION, false), (RULES_REVISION, true)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[index::GRIZZLY_BEARS],
            &[index::MEMNITE],
            &[],
        );
        let source = lk::obj(&e, P0, card);
        if matches!(when, When::Entry) {
            cast_with_floating(&mut e, P0, index::MEMNITE);
        }
        pass_until(&mut e, |e| {
            e.state()
                .zones
                .list(ZoneLocation::Stack)
                .last()
                .is_some_and(|id| {
                    e.state()
                        .object(*id)
                        .unwrap()
                        .ability
                        .is_some_and(|loc| loc.source == source)
                })
        });
        assert!(!lk::tapped(&e, source));
        let before = lk::cards_in_hand(&e, P1);
        depart_and_resolve(&mut e, source, back, revision);
        let yes = revision >= 9;
        match when {
            When::End => assert_eq!(lk::life(&e, P0), if yes { 17 } else { 20 }),
            When::Draw => assert_eq!(lk::cards_in_hand(&e, P1), before + usize::from(yes)),
            When::Entry => assert_eq!(lk::token_names(&e, P0).len(), usize::from(yes)),
            When::Combat => assert_eq!(
                matches!(
                    e.pending(),
                    Pending::ChooseCards { player: P1, .. } | Pending::YesNo { player: P1, .. }
                ),
                yes
            ),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Check {
    Power,
    Attacked,
    Equipped,
    Enchanted,
    Modal,
}

pub fn attack(card: CardIndex, check: Check) {
    for (revision, back) in [(8, false), (RULES_REVISION, false), (RULES_REVISION, true)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::BONESPLITTER, index::GRIZZLY_BEARS],
            &[index::MEMNITE],
            &[index::HOLY_STRENGTH],
            &[],
        );
        let source = lk::obj(&e, P0, card);
        let equipment = lk::obj(&e, P0, index::BONESPLITTER);
        let target = lk::obj(&e, P1, index::MEMNITE);
        match check {
            Check::Enchanted => {
                lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
                lk::cast_at(&mut e, P0, index::HOLY_STRENGTH, &[source], &[]);
            }
            Check::Power => lk::set_counters(&mut e, source, CounterKind::P1P1, 4),
            Check::Equipped | Check::Modal => {
                e.dev_state_mut(P0).unwrap().attach(equipment, source);
                e.refresh_offer();
            }
            Check::Attacked => {}
        }
        assert!(lk::attackers_offered(&mut e).contains(&source));
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(source, Defender::Player(P1))],
            },
        )
        .unwrap();
        if matches!(check, Check::Attacked) {
            pass_until(&mut e, |e| !stack_is_empty(e));
        }
        if matches!(check, Check::Modal) {
            e.apply(P0, PlayerAction::ChooseMode(0)).unwrap();
            lk::aim(&mut e, &[], &[P1]);
        }
        if matches!(check, Check::Enchanted) {
            lk::aim(&mut e, &[target], &[]);
        }
        let before = lk::cards_in_hand(&e, P0);
        depart_and_resolve(&mut e, source, back, revision);
        if revision >= 9 {
            match check {
                Check::Enchanted => assert_eq!(lk::zone_of(&e, target), Zone::Exile),
                Check::Power => assert_eq!(lk::cards_in_hand(&e, P0), before + 1),
                Check::Attacked => assert!(matches!(e.pending(), Pending::ChooseCards { .. })),
                Check::Equipped | Check::Modal => assert_eq!(lk::life(&e, P1), 19),
            }
        }
    }
}

pub fn bestow(card: CardIndex, discard: bool) {
    use baylee_engine::choice::CastModeKind;
    for (revision, back) in [(8, false), (RULES_REVISION, false), (RULES_REVISION, true)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS],
            &[],
            &[card, index::MEMNITE],
            &[],
        );
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::float(
            &mut e,
            P0,
            &[(
                if discard {
                    ManaColor::Black
                } else {
                    ManaColor::Red
                },
                7,
            )],
        );
        cast_with_floating(&mut e, P0, card);
        let Pending::ChooseCastMode { options, .. } = e.pending() else {
            panic!("{:?}", e.pending())
        };
        let slot = options
            .iter()
            .position(|o| o.kind == CastModeKind::Bestow)
            .unwrap();
        e.apply(P0, PlayerAction::ChooseMode(slot)).unwrap();
        lk::aim(&mut e, &[bear], &[]);
        lk::settle(&mut e);
        let aura = lk::obj(&e, P0, card);
        assert_eq!(e.state().object(aura).unwrap().attached_to, Some(bear));
        activate(&mut e, P0, card, 0);
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            let payment = in_hand(&e, P0, index::MEMNITE).unwrap();
            lk::choose(&mut e, &[payment]);
        }
        assert!(!stack_is_empty(&e));
        leave(&mut e, aura, back);
        lk::settle(&mut e);
        let expected = if revision < 9 {
            (2, 2)
        } else if discard {
            (4, 4)
        } else {
            (3, 2)
        };
        assert_eq!(
            pt(&e, bear),
            expected,
            "returned = {back}, revision {revision}"
        );
    }
}

/// "Deals damage equal to its power" does not require the two
/// creatures still to be able to fight (CR 608.2h, 701.14).
pub fn deal(card: CardIndex) {
    for (revision, back) in [(8, false), (RULES_REVISION, false), (RULES_REVISION, true)] {
        let mut e = lk::game_at(revision, SEED, &[card], &[index::GRIZZLY_BEARS], &[], &[]);
        let dealer = lk::obj(&e, P0, card);
        let target = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        activate(&mut e, P0, card, 0);
        lk::aim(&mut e, &[target], &[]);
        leave(&mut e, dealer, back);
        lk::settle(&mut e);
        assert_eq!(
            lk::zone_of(&e, target),
            if revision >= 9 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            lk::damage_on(&e, dealer),
            0,
            "the returning permanent is a new object"
        );
    }
}

/// Only the departed Ring with eight night counters can make the tokens.
pub fn night(card: CardIndex) {
    for (revision, count, back) in [
        (8, 8, false),
        (RULES_REVISION, 7, false),
        (RULES_REVISION, 8, false),
        (RULES_REVISION, 8, true),
    ] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        let source = lk::obj(&e, P0, card);
        lk::set_counters(&mut e, source, baylee_cards_dsl::counters::NIGHT, count);
        pass_until(&mut e, |e| !stack_is_empty(e));
        leave(&mut e, source, back);
        lk::settle(&mut e);
        let expected = if revision >= 9 && count == 8 { 8 } else { 0 };
        assert_eq!(lk::token_names(&e, P0).len(), expected);
    }
}

/// The instant still has free flashback if the attacking Mount was saddled.
pub fn saddle(card: CardIndex) {
    for (revision, back) in [(8, false), (RULES_REVISION, false), (RULES_REVISION, true)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::AIR_ELEMENTAL],
            &[],
            &[index::THOUGHT_SCOUR],
            &[],
        );
        let source = lk::obj(&e, P0, card);
        let rider = lk::obj(&e, P0, index::AIR_ELEMENTAL);
        let spell = hand_to_graveyard(&mut e, P0, index::THOUGHT_SCOUR);
        activate(&mut e, P0, card, 0);
        lk::choose(&mut e, &[rider]);
        lk::settle(&mut e);
        lk::attack(&mut e, &[source]);
        lk::block(&mut e, &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[spell], &[]);
        leave(&mut e, source, back);
        lk::settle(&mut e);
        let Pending::Priority { legal, .. } = e.pending() else {
            panic!("expected priority")
        };
        assert_eq!(legal.castable.contains(&spell), revision >= 9);
    }
}

pub fn soul(card: CardIndex) {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[index::SOL_RING], &[]);
        let source = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::Black, 1)]);
        cast_with_floating(&mut e, P0, index::SOL_RING);
        assert_eq!(e.state().zones.list(ZoneLocation::Stack).len(), 2);
        lk::set_counters(&mut e, source, baylee_cards_dsl::counters::SOUL, 1);
        lk::settle(&mut e);
        assert_eq!(lk::token_names(&e, P0).len(), usize::from(revision < 9));
    }
}

pub fn reinforcements(card: CardIndex) {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[index::RAISE_THE_ALARM], &[]);
        let source = lk::obj(&e, P0, card);
        lk::attack(&mut e, &[source]);
        lk::block(&mut e, &[]);
        lk::to_step(&mut e, P0, baylee_engine::turn::Step::CombatDamage);
        assert_eq!(stack_is_empty(&e), revision < 9);
        let before = lk::cards_in_hand(&e, P0);
        lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
        lk::cast_at(&mut e, P0, index::RAISE_THE_ALARM, &[], &[]);
        assert_eq!(
            lk::cards_in_hand(&e, P0),
            before - usize::from(revision < 9)
        );
    }
}

pub fn animation(card: CardIndex) {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::SOL_RING],
            &[index::GRIZZLY_BEARS],
            &[],
            &[],
        );
        let source = lk::obj(&e, P0, card);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        lk::use_ability(&mut e, P0, card, 1, &[], &[]);
        lk::attack(&mut e, &[source]);
        lk::block(&mut e, &[(bear, source)]);
        pass_until(&mut e, |e| !stack_is_empty(e));
        let state = e.dev_state_mut(P0).unwrap();
        state
            .effects
            .remove_where(|fx| matches!(fx.modifier, baylee_cards_dsl::Modifier::AddType(_)));
        state.invalidate_projections();
        state.refresh_characteristics();
        e.refresh_offer();
        assert!(!types(&e, source).contains(TypeSet::CREATURE));
        lk::go_on(&mut e);
        assert_eq!(
            matches!(e.pending(), Pending::ChooseCards { .. })
                || on_battlefield(&e, P0, card).is_none(),
            revision < 9
        );
    }
}

pub fn exile(card: CardIndex) {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::MOWU_LOYAL_COMPANION],
            &[],
            &[],
            &[],
        );
        let source = lk::obj(&e, P0, card);
        let attacker = lk::obj(&e, P0, index::MOWU_LOYAL_COMPANION);
        leave(&mut e, source, false);
        lk::attack(&mut e, &[attacker]);
        lk::block(&mut e, &[]);
        assert!(!stack_is_empty(&e));
        let trigger = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
        e.dev_state_mut(P0)
            .unwrap()
            .move_object(
                source,
                ZoneLocation::Hand(P0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        e.refresh_offer();
        lk::settle(&mut e);
        let resolved = e.journal().entries().iter().any(|entry| matches!(entry.event, GameEvent::StackObjectResolved{object} if object == trigger));
        assert_eq!(resolved, revision < 9);
        if revision >= 9 {
            assert_eq!(lk::zone_of(&e, source), Zone::Hand);
        }
    }
}
