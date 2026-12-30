//! Peregrin Took adds one Food to each token creation. Investigating
//! twice must therefore leave two Foods as well as two Clues (CR 701.16).
use super::legends_kit::{self as lk, P0, P1};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};

fn check(count: usize, play: impl Fn(u16) -> Engine<RegistryLookup>) {
    for revision in [8, RULES_REVISION] {
        let e = play(revision);
        let tokens = lk::token_names(&e, P0);
        let made = |name: &str| tokens.iter().filter(|s| s.as_str() == name).count();
        assert_eq!(made("Clue"), count, "{tokens:?}");
        assert_eq!(
            made("Food"),
            if revision < 9 { 1 } else { count },
            "revision {revision}, {tokens:?}"
        );
    }
}

fn table(revision: u16, hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = lk::game_at(revision, SEED, &[index::PEREGRIN_TOOK], &[], hand, &[]);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 8), (ManaColor::White, 8)]);
    e
}

pub fn enter(card: CardIndex, count: usize) {
    check(count, |revision| {
        let seats = if card == index::ETHEREAL_INVESTIGATOR {
            3
        } else {
            2
        };
        let mut e = Duel::table(SEED, forest(), seats)
            .at_revision(revision)
            .battlefield(0, &[index::PEREGRIN_TOOK])
            .hand(0, &[card, index::MEMNITE])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        lk::float(
            &mut e,
            P0,
            &[
                (ManaColor::White, 6),
                (ManaColor::Blue, 6),
                (ManaColor::Black, 6),
                (ManaColor::Red, 6),
                (ManaColor::Green, 6),
            ],
        );
        lk::cast_until_asked(&mut e, P0, card);
        for _ in 0..8 {
            match e.pending() {
                Pending::ChooseCastMode { player, .. } => {
                    let mode = if card == index::CONSTABLE_ODO {
                        CastModeKind::Mode(1)
                    } else if card == index::TIVIT_SELLER_OF_SECRETS {
                        CastModeKind::VoteOption(0)
                    } else {
                        CastModeKind::Normal
                    };
                    e.apply(
                        *player,
                        PlayerAction::ChooseMode(choose_cast_kind(&e, mode)),
                    )
                    .unwrap();
                }
                Pending::YesNo { player, prompt, .. } => {
                    e.apply(
                        *player,
                        PlayerAction::YesNo(!matches!(prompt, YesNoPrompt::AdditionalVote)),
                    )
                    .unwrap();
                }
                Pending::ChooseCards { .. } => {
                    let payment = in_hand(&e, P0, index::MEMNITE).unwrap();
                    lk::choose(&mut e, &[payment]);
                }
                Pending::Priority { .. } if stack_is_empty(&e) => return e,
                other => panic!("unexpected question {other:?}"),
            }
            lk::go_on(&mut e);
        }
        panic!("entry did not finish")
    });
}

pub fn attack(card: CardIndex, with_second: bool) {
    check(2, |revision| {
        let mut e = lk::game_at(revision, SEED, &[index::PEREGRIN_TOOK, card], &[], &[], &[]);
        let source = lk::obj(&e, P0, card);
        let mut attackers = vec![source];
        if with_second {
            attackers.push(lk::obj(&e, P0, index::PEREGRIN_TOOK));
        } else {
            lk::set_counters(&mut e, source, CounterKind::P1P1, 1);
        }
        lk::attack(&mut e, &attackers);
        lk::block(&mut e, &[]);
        lk::through_combat(&mut e);
        e
    });
}

pub fn counter(card: CardIndex) {
    check(3, |revision| {
        let mut e = table(revision, &[index::MEMNITE, card]);
        cast_with_floating(&mut e, P0, index::MEMNITE);
        let spell = e.state().zones.list(ZoneLocation::Stack)[0];
        lk::cast_at(&mut e, P0, card, &[spell], &[]);
        e
    });
}

pub fn exile(card: CardIndex) {
    check(2, |revision| {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK],
            &[index::MEMNITE, index::GRIZZLY_BEARS],
            &[card],
            &[],
        );
        let targets = [
            lk::obj(&e, P1, index::MEMNITE),
            lk::obj(&e, P1, index::GRIZZLY_BEARS),
        ];
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3), (ManaColor::White, 1)]);
        lk::cast_modal(&mut e, P0, card, 0, 2, &targets, &[]);
        e
    });
}

pub fn adventure(card: CardIndex) {
    check(2, |revision| {
        let mut e = table(revision, &[card]);
        cast_with_floating(&mut e, P0, card);
        let mode = choose_cast_kind(&e, CastModeKind::Face(1));
        e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
        e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
        lk::settle(&mut e);
        e
    });
}

pub fn flashback(card: CardIndex) {
    check(2, |revision| {
        let mut e = table(revision, &[card]);
        let id = hand_to_graveyard(&mut e, P0, card);
        e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
        if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
            let mode = choose_cast_kind(&e, CastModeKind::Flashback);
            e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
        }
        lk::settle(&mut e);
        e
    });
}

pub fn evolve(card: CardIndex) {
    check(2, |revision| {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK, card],
            &[],
            &[index::DRAGONSCALE_BOON],
            &[],
        );
        let source = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
        lk::cast_at(&mut e, P0, index::DRAGONSCALE_BOON, &[source], &[]);
        e
    });
}
