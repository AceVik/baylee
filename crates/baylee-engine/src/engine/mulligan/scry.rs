//! Adventure scries once in starting-player order before turn one.
//! Keep the question inside the opening window so the normal seat masks,
//! clocks and concession handling cover it unchanged.

use super::{CardLookup, Engine, PlayerId, ZoneLocation};
use crate::choice::ArrangePlace;

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    pub(super) fn opening_scry_depth(&self, player: PlayerId) -> u8 {
        self.house_rules
            .adventure
            .iter()
            .find(|start| start.seat == player.get())
            .map_or(0, |start| start.scry)
    }

    pub(super) fn offer_opening_scry(&mut self, player: PlayerId) -> bool {
        let depth = self.opening_scry_depth(player);
        if depth == 0 {
            return false;
        }
        let cards: Vec<_> = self
            .state
            .zones
            .list(ZoneLocation::Library(player))
            .iter()
            .rev()
            .take(usize::from(depth))
            .copied()
            .collect();
        if cards.is_empty() {
            self.state.record_player_scried(player, depth);
            return false;
        }
        let question = crate::resolve::look_question(player, cards, ArrangePlace::LibraryBottom);
        let window = self.mulligans.as_mut().expect("the window is open");
        window[usize::from(player.get())].question = Some(question.clone());
        self.pending = question;
        self.awaiting_answer = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::{ArrangePrompt, Pending, PlayerAction};
    use crate::engine::testkit::{Duel, RegistryLookup, basic_forest, scry_piles};
    use baylee_core::ids::ObjectId;
    use baylee_core::preset::{AdventureStart, HouseRules};

    fn table(seats: usize) -> Engine<RegistryLookup> {
        Duel::table(387, basic_forest(), seats)
            .without_capabilities()
            .house_rules(HouseRules {
                adventure: vec![
                    AdventureStart {
                        seat: 0,
                        scry: 3,
                        ..AdventureStart::default()
                    },
                    AdventureStart {
                        seat: 1,
                        scry: 1,
                        ..AdventureStart::default()
                    },
                ],
                free_mulligans: Some(0),
                ..crate::engine::testkit::house_rules()
            })
            .start()
    }

    fn library(engine: &Engine<RegistryLookup>, seat: PlayerId) -> &[ObjectId] {
        engine.state().zones.list(ZoneLocation::Library(seat))
    }

    #[test]
    fn opening_scry_waits_for_bottoms_and_keeps_each_seats_library_private() {
        let mut engine = table(2);
        engine.state.per_turn.deeds.tracked = true;
        let [a, b] = [0, 1].map(PlayerId::new);
        engine.apply(a, PlayerAction::MulliganKeep).unwrap();
        engine.apply(b, PlayerAction::MulliganTake).unwrap();
        engine.apply(b, PlayerAction::MulliganKeep).unwrap();
        assert!(matches!(
            engine.pending(),
            Pending::MulliganBottom { count: 1, .. }
        ));
        assert!(engine.pending_for(a).is_none());
        let card = engine.state().zones.list(ZoneLocation::Hand(b))[0];
        engine
            .apply(
                b,
                PlayerAction::ChooseObjects {
                    objects: vec![card],
                },
            )
            .unwrap();

        assert!(engine.information_pending_for(b).is_none());
        let Some(Pending::Arrange {
            cards,
            piles,
            prompt: ArrangePrompt::Scry,
            ..
        }) = engine.pending_for(a)
        else {
            panic!("first seat scries")
        };
        assert_eq!(*piles, scry_piles(3));
        let [first, second, third] = [cards[0], cards[1], cards[2]];
        let original = library(&engine, a);
        assert_eq!(
            cards,
            &original.iter().rev().take(3).copied().collect::<Vec<_>>()
        );
        let invalid = PlayerAction::Arrange {
            piles: vec![vec![first, first], vec![third]],
        };
        let answer = PlayerAction::Arrange {
            piles: vec![vec![third, first], vec![second]],
        };
        let before = engine.snapshot_hash();
        assert!(engine.apply(a, invalid).is_err());
        assert!(engine.apply(b, answer.clone()).is_err());
        assert_eq!(engine.snapshot_hash(), before);
        engine.apply(a, answer).unwrap();
        assert_eq!(
            engine.state().per_turn.deeds.items.as_slice(),
            [(a, baylee_cards_dsl::TurnDeed::Scry)]
        );
        let updated = library(&engine, a);
        assert_eq!(updated[0], second);
        assert_eq!(&updated[updated.len() - 2..], &[first, third]);

        assert!(engine.information_pending_for(a).is_none());
        let Some(Pending::Arrange { cards, .. }) = engine.pending_for(b) else {
            panic!("second seat scries")
        };
        assert_eq!(cards.len(), 1);
        let top = cards[0];
        engine
            .apply(
                b,
                PlayerAction::Arrange {
                    piles: vec![vec![], vec![top]],
                },
            )
            .unwrap();
        assert_eq!(&library(&engine, b)[..2], &[top, card]);
        assert!(matches!(engine.pending(), Pending::Priority { .. }));
        assert!(
            engine.state().per_turn.deeds.items.is_empty(),
            "nobody has scried in the first turn"
        );
    }

    #[test]
    fn a_concession_during_opening_scry_advances_to_the_next_living_seat() {
        let mut engine = table(3);
        let [a, b, c] = [0, 1, 2].map(PlayerId::new);
        for seat in [b, c, a] {
            engine.apply(seat, PlayerAction::MulliganKeep).unwrap();
        }
        assert!(matches!(
            engine.pending_for(a),
            Some(Pending::Arrange { .. })
        ));
        engine.apply(a, PlayerAction::Concede).unwrap();
        let Some(Pending::Arrange { cards, .. }) = engine.pending_for(b) else {
            panic!("next living seat scries")
        };
        let top = cards[0];
        engine
            .apply(
                b,
                PlayerAction::Arrange {
                    piles: vec![vec![top], vec![]],
                },
            )
            .unwrap();
        assert!(matches!(engine.pending(), Pending::Priority { player, .. } if *player == b));
    }
}
