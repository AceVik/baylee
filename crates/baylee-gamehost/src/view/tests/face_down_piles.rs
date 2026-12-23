//! What each seat learns of a face-down pile
//! (`Effect::SeparateFaceDownAndFaceUp`): Riddles in the Dark at a table of
//! three, where one player separates, one chooses and one looks on.
use super::*;
use baylee_core::generated::index;
use baylee_engine::event::Cause;
use baylee_engine::zone::{Zone, ZonePosition};
use baylee_view::{LogEvent, LogObject};

const SEPARATES: PlayerId = PlayerId::new(0);
const CHOOSES: PlayerId = PlayerId::new(1);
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
}

impl Table {
    /// Riddles in the Dark resolves and its controller is asked to separate.
    /// The four cards were in a hand before, so they keep handles somebody
    /// may have seen.
    fn new() -> Self {
        let entry = |card| DeckEntry {
            rule_print: None,
            choices: baylee_core::card_metadata::DeckChoices::default(),
            card,
            print: PrintRef::new(0),
        };
        let mut preset = mixed_print_preset();
        preset.seats.push(preset.seats[1].clone());
        preset.seats[0].starting_battlefield = vec![entry(island()); 3];
        preset.seats[0].starting_hand = Some(
            [index::RIDDLES_IN_THE_DARK]
                .into_iter()
                .chain(TOP.map(|(card, _)| card))
                .map(entry)
                .collect(),
        );
        let mut engine = Engine::new(&preset, Registry).expect("game starts");
        settle(&mut engine, None);
        let held = |engine: &Engine<Registry>, card| {
            own_hand(engine.state(), SEPARATES)
                .iter()
                .find(|held| held.card.index == card)
                .expect("in hand")
                .id
        };
        let top: Vec<ObjectId> = TOP.iter().map(|(card, _)| held(&engine, *card)).collect();
        for &card in top.iter().rev() {
            engine
                .dev_state_mut(SEPARATES)
                .expect("a dev seat")
                .move_object(
                    card,
                    ZoneLocation::Library(SEPARATES),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .expect("onto the library");
        }
        let log = crate::log::GameLog::new(engine.state());
        let mut table = Self { engine, log, top };
        let Pending::Priority { legal, .. } = table.engine.pending().clone() else {
            panic!("priority")
        };
        for source in legal.mana_abilities {
            table.answer(SEPARATES, PlayerAction::ActivateManaAbility { source });
        }
        let card = held(&table.engine, index::RIDDLES_IN_THE_DARK);
        table.answer(SEPARATES, PlayerAction::CastSpell { card });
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
    /// its log.
    fn sent(&self, seat: PlayerId) -> String {
        format!(
            "{:?} {:?} {:?}",
            seen_by(&self.engine, seat),
            self.engine.pending_for(seat),
            self.log.told(seat, 0, self.log.len())
        )
    }

    /// Holds that nothing sent to `seat` says which card one of `cards`,
    /// places in [`TOP`], is or was.
    fn assert_unknown(&self, seat: PlayerId, cards: core::ops::Range<usize>, when: &str) {
        let sent = self.sent(seat);
        for i in cards {
            for word in [TOP[i].1.to_string(), format!("{:?}", self.top[i])] {
                assert!(!sent.contains(&word), "{when}: {seat:?} is told {word}");
            }
        }
    }

    fn looks_at(&self, seat: PlayerId) -> Vec<ObjectId> {
        let view = seen_by(&self.engine, seat);
        view.looking_at.iter().map(|o| o.id).collect()
    }
}

#[test]
fn a_face_down_pile_tells_each_seat_only_what_it_may_know() {
    let mut table = Table::new();
    let top = table.top.clone();

    assert_eq!(table.looks_at(SEPARATES), top, "both piles are theirs");
    for seat in [CHOOSES, LOOKS_ON] {
        assert!(table.looks_at(seat).is_empty());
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
    for seat in [CHOOSES, LOOKS_ON] {
        table.assert_unknown(seat, 0..2, "choosing");
        let shown = table.log.told(seat, 0, table.log.len());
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

    table.answer(CHOOSES, PlayerAction::ChooseMode(0));
    let zone = |id: &ObjectId| table.engine.state().object(*id).expect("a card").zone;
    assert!(top[..2].iter().all(|id| zone(id) == Zone::Hand));
    assert!(top[2..].iter().all(|id| zone(id) == Zone::Graveyard));
    for seat in [CHOOSES, LOOKS_ON] {
        table.assert_unknown(seat, 0..2, "in the hand");
    }
    let journal = format!("{:?}", table.engine.journal().entries());
    assert!(
        journal.contains(&format!("{:?}", top[0])),
        "the move is kept"
    );
}
