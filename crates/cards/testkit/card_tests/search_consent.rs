//! Consent to search is separate from finding a card (CR 701.23).
use super::legends_kit::{self as lk, P0, P1};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::event::GameEvent;

pub fn check(card: CardIndex, partner: Option<CardIndex>) {
    for (revision, accept) in [(8, true), (RULES_REVISION, false), (RULES_REVISION, true)] {
        let available = partner.filter(|&mate| {
            revision >= 9
                && baylee_cards::by_index(mate)
                    .is_some_and(|def| def.coverage != baylee_cards_dsl::Coverage::Unimplemented)
        });
        let mut e = lk::game_at(revision, SEED, &[], &[], &[card], available.as_slice());
        let mate = available.map(|mate| lk::put_on_top(&mut e, P1, mate));
        let before = e.state().journal.last_seq();
        lk::float(
            &mut e,
            P0,
            &[
                (ManaColor::White, 8),
                (ManaColor::Blue, 8),
                (ManaColor::Black, 8),
                (ManaColor::Red, 8),
                (ManaColor::Green, 8),
            ],
        );
        cast_with_floating(&mut e, P0, card);
        lk::go_on(&mut e);
        match e.pending() {
            Pending::ChooseTargets { .. } => lk::aim(&mut e, &[], &[P1]),
            Pending::ChoosePlayer { .. } => lk::aim_player(&mut e, P1),
            pending => panic!("target player expected, got {pending:?}"),
        }
        lk::go_on(&mut e);
        let counts = |e: &Engine<RegistryLookup>| {
            let mut events = (0, 0);
            for entry in e
                .state()
                .journal
                .entries()
                .iter()
                .filter(|entry| entry.seq > before)
            {
                match entry.event {
                    GameEvent::LibrarySearched { player } if player == P1 => events.0 += 1,
                    GameEvent::Shuffled { player, .. } if player == P1 => events.1 += 1,
                    _ => {}
                }
            }
            events
        };
        if revision >= 9 {
            assert_eq!(counts(&e), (0, 0));
            lk::may(&mut e, P1, accept);
        }
        if let Pending::ChooseCards {
            player, options, ..
        } = e.pending()
        {
            assert!(accept);
            assert_eq!(*player, P1);
            if partner.is_some() {
                assert_eq!(options.as_slice(), mate.as_slice());
            } else {
                assert!(!options.is_empty());
            }
            lk::choose(&mut e, mate.as_slice());
            lk::go_on(&mut e);
        }
        assert_eq!(counts(&e), if accept { (1, 1) } else { (0, 0) });
        if let Some(id) = mate {
            assert_eq!(
                lk::zone_of(&e, id),
                if accept { Zone::Hand } else { Zone::Library }
            );
        }
    }
}
