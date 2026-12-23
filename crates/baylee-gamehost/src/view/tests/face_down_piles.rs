//! What each seat and a spectator learn of a face-down pile
//! (`Effect::SeparateFaceDownAndFaceUp`) at a table of three: Riddles in the
//! Dark, whose caster separates and another player chooses, and Fortune's
//! Favor, whose caster chooses among the piles an opponent separated.
use super::super::SPECTATOR;
use super::*;
use baylee_core::generated::index;
use baylee_engine::event::Cause;
use baylee_engine::zone::{Zone, ZonePosition};
use baylee_view::{LogEvent, LogObject};

const CASTS: PlayerId = PlayerId::new(0);
const ASKED: PlayerId = PlayerId::new(1);
const LOOKS_ON: PlayerId = PlayerId::new(2);

/// The library's top four, the top one first. The first two go face down.
const TOP: [(CardIndex, &str); 4] = [
    (index::LIGHTNING_BOLT, "Lightning Bolt"),
    (index::GRIZZLY_BEARS, "Grizzly Bears"),
    (index::GIANT_GROWTH, "Giant Growth"),
    (index::DARK_RITUAL, "Dark Ritual"),
];

struct Table {
    engine: Engine<Registry>,
    log: crate::log::GameLog,
    top: Vec<ObjectId>,
    /// The log lines of the setup: [`CASTS`] had the four cards in hand and
    /// saw them go to the library, before any pile.
    setup: usize,
}

impl Table {
    /// `spell` resolves, aimed at [`ASKED`] if it has a target, and the first
    /// question of it is open. The four cards were in a hand before, so they
    /// keep handles somebody may have seen.
    fn new(spell: CardIndex, islands: usize) -> Self {
        let entry = |card| DeckEntry {
            rule_print: None,
            choices: baylee_core::card_metadata::DeckChoices::default(),
            card,
            print: PrintRef::new(0),
        };
        let mut preset = mixed_print_preset();
        preset.seats.push(preset.seats[1].clone());
        preset.seats[0].starting_battlefield = vec![entry(island()); islands];
        preset.seats[0].starting_hand = Some(
            [spell]
                .into_iter()
                .chain(TOP.map(|(card, _)| card))
                .map(entry)
                .collect(),
        );
        let mut engine = Engine::new(&preset, Registry).expect("game starts");
        settle(&mut engine, None);
        let held = |engine: &Engine<Registry>, card| {
            own_hand(engine.state(), CASTS)
                .iter()
                .find(|held| held.card.index == card)
                .expect("in hand")
                .id
        };
        let top: Vec<ObjectId> = TOP.iter().map(|(card, _)| held(&engine, *card)).collect();
        for &card in top.iter().rev() {
            engine
                .dev_state_mut(CASTS)
                .expect("a dev seat")
                .move_object(
                    card,
                    ZoneLocation::Library(CASTS),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .expect("onto the library");
        }
        let log = crate::log::GameLog::new(engine.state());
        let setup = log.len();
        let mut table = Self {
            engine,
            log,
            top,
            setup,
        };
        let Pending::Priority { legal, .. } = table.engine.pending().clone() else {
            panic!("priority")
        };
        for source in legal.mana_abilities {
            table.answer(CASTS, PlayerAction::ActivateManaAbility { source });
        }
        let card = held(&table.engine, spell);
        table.answer(CASTS, PlayerAction::CastSpell { card });
        if matches!(table.engine.pending(), Pending::ChoosePlayer { .. }) {
            table.answer(CASTS, PlayerAction::ChoosePlayer(ASKED));
        }
        while let Pending::Priority { player, .. } = *table.engine.pending() {
            table.answer(player, PlayerAction::PassPriority);
        }
        table
    }

    fn answer(&mut self, seat: PlayerId, action: PlayerAction) {
        self.engine.apply(seat, action).expect("a legal answer");
        self.log.consume(self.engine.state());
    }

    /// Everything the host may send `seat` now: its view, its question and
    /// its log; a spectator has no question.
    fn sent(&self, seat: PlayerId) -> String {
        if seat == SPECTATOR {
            let nobody = SeatSet::new();
            let view = spectator_view(self.engine.state(), 1, None, nobody, nobody, &[], &[]);
            return format!("{view:?} {:?}", self.log.told(seat, 0, self.log.len()));
        }
        let from = if seat == CASTS { self.setup } else { 0 };
        format!(
            "{:?} {:?} {:?}",
            seen_by(&self.engine, seat),
            self.engine.pending_for(seat),
            self.log.told(seat, from, self.log.len())
        )
    }

    /// Holds that nothing sent to `seat` says which card one of `cards`,
    /// places in [`TOP`], is or was.
    fn assert_unknown(&self, seat: PlayerId, cards: core::ops::Range<usize>, when: &str) {
        let sent = self.sent(seat);
        for i in cards {
            for word in [TOP[i].1.to_string(), format!("{:?}", self.top[i])] {
                if let Some(at) = sent.find(&word) {
                    let around: String = sent[..at + word.len()].chars().rev().take(200).collect();
                    let around: String = around.chars().rev().collect();
                    panic!("{when}: {seat:?} is told {word}: …{around}");
                }
            }
        }
    }

    fn looks_at(&self, seat: PlayerId) -> Vec<ObjectId> {
        let view = seen_by(&self.engine, seat);
        view.looking_at.iter().map(|o| o.id).collect()
    }
}

impl Table {
    /// Holds that `seats` have been told the face-up pile by name and nothing
    /// of the other one.
    fn assert_told_the_face_up_pile(&self, seats: &[PlayerId]) {
        for &seat in seats {
            self.assert_unknown(seat, 0..2, "choosing");
            let shown = self.log.told(seat, 0, self.log.len());
            assert!(
                shown.iter().any(|line| matches!(
                    &line.event,
                    LogEvent::Revealed { cards, .. }
                        if cards.iter().zip(&TOP[2..]).all(|(card, (_, is))| matches!(
                            card, LogObject::Known { name, .. } if name == is
                        )) && cards.len() == 2
                )),
                "{seat:?} is told the face-up pile: {shown:?}"
            );
        }
    }
}

#[test]
fn a_face_down_pile_tells_each_seat_only_what_it_may_know() {
    const SEPARATES: PlayerId = CASTS;
    const CHOOSES: PlayerId = ASKED;
    let mut table = Table::new(index::RIDDLES_IN_THE_DARK, 3);
    let top = table.top.clone();

    assert_eq!(table.looks_at(SEPARATES), top, "both piles are theirs");
    for seat in [CHOOSES, LOOKS_ON] {
        assert!(table.looks_at(seat).is_empty());
    }
    for seat in [CHOOSES, LOOKS_ON, SPECTATOR] {
        table.assert_unknown(seat, 0..4, "separating");
    }

    table.answer(
        SEPARATES,
        PlayerAction::ChooseObjects {
            objects: top[..2].to_vec(),
        },
    );
    table.answer(SEPARATES, PlayerAction::ChoosePlayer(CHOOSES));
    let Some(Pending::ChoosePile { piles, .. }) = table.engine.pending_for(CHOOSES) else {
        panic!("the piles, got {:?}", table.engine.pending())
    };
    assert_eq!((piles[0].len(), &piles[1][..]), (2, &top[2..]));
    assert_eq!(table.looks_at(CHOOSES), top[2..], "the face-up pile alone");
    assert!(table.engine.pending_for(LOOKS_ON).is_none());
    assert!(table.looks_at(LOOKS_ON).is_empty());
    table.assert_told_the_face_up_pile(&[CHOOSES, LOOKS_ON, SPECTATOR]);

    table.answer(CHOOSES, PlayerAction::ChooseMode(0));
    let zone = |id: &ObjectId| table.engine.state().object(*id).expect("a card").zone;
    assert!(top[..2].iter().all(|id| zone(id) == Zone::Hand));
    assert!(top[2..].iter().all(|id| zone(id) == Zone::Graveyard));
    for seat in [CHOOSES, LOOKS_ON, SPECTATOR] {
        table.assert_unknown(seat, 0..2, "in the hand");
    }
    let journal = format!("{:?}", table.engine.journal().entries());
    assert!(
        journal.contains(&format!("{:?}", top[0])),
        "the move is kept"
    );
}

/// The cards are the chooser's own, and still they learn nothing of the pile
/// an opponent put face down until they have taken it.
#[test]
fn an_opponent_who_separates_is_the_only_one_who_knows_the_face_down_pile() {
    const SEPARATES: PlayerId = ASKED;
    const CHOOSES: PlayerId = CASTS;
    let mut table = Table::new(index::FORTUNE_S_FAVOR, 4);
    let top = table.top.clone();

    assert_eq!(table.looks_at(SEPARATES), top, "both piles are theirs");
    for seat in [CHOOSES, LOOKS_ON] {
        assert!(table.engine.pending_for(seat).is_none());
        assert!(table.looks_at(seat).is_empty());
    }
    for seat in [CHOOSES, LOOKS_ON, SPECTATOR] {
        table.assert_unknown(seat, 0..4, "separating");
    }

    table.answer(
        SEPARATES,
        PlayerAction::ChooseObjects {
            objects: top[..2].to_vec(),
        },
    );
    let Some(Pending::ChoosePile { piles, .. }) = table.engine.pending_for(CHOOSES) else {
        panic!("the piles, got {:?}", table.engine.pending())
    };
    assert_eq!((piles[0].len(), &piles[1][..]), (2, &top[2..]));
    assert_eq!(table.looks_at(CHOOSES), top[2..], "the face-up pile alone");
    assert!(table.engine.pending_for(LOOKS_ON).is_none());
    assert!(table.looks_at(LOOKS_ON).is_empty());
    table.assert_told_the_face_up_pile(&[CHOOSES, LOOKS_ON, SPECTATOR]);

    table.answer(CHOOSES, PlayerAction::ChooseMode(0));
    let hand: Vec<ObjectId> = own_hand(table.engine.state(), CHOOSES)
        .iter()
        .map(|card| card.id)
        .collect();
    assert!(top[..2].iter().all(|id| hand.contains(id)));
    for seat in [LOOKS_ON, SPECTATOR] {
        table.assert_unknown(seat, 0..2, "in the hand");
    }
}
