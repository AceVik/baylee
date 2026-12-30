//! Which throws are news, and which of them are one throw.

use super::*;
use crate::test_support::ViewBuilder;

fn p(seat: u8) -> PlayerId {
    PlayerId::new(seat)
}

fn entry(event: LogEvent) -> LogEntry {
    LogEntry {
        step: None,
        turn: 3,
        repeat: 1,
        at: 0,
        event,
        phase: None,
    }
}

fn rolled(player: PlayerId, sides: u32, result: u32) -> LogEntry {
    entry(LogEvent::DiceRolled {
        player,
        sides,
        result,
    })
}

fn flipped(player: PlayerId, won: bool) -> LogEntry {
    entry(LogEvent::CoinFlipped { player, won })
}

fn hear(throws: &mut Throws, from: u32, seq: u64, entries: &[LogEntry]) {
    let mut view = ViewBuilder::new(3).build();
    view.seq = seq;
    let tail = LogTail {
        from,
        entries: entries.to_vec(),
    };
    throws.heard(&tail, &view, entries);
}

/// A socket that has been told the log so far.
fn attached() -> Throws {
    let mut throws = Throws::default();
    hear(
        &mut throws,
        0,
        1,
        &[rolled(p(0), 20, 3), flipped(p(1), true)],
    );
    assert!(!throws.waits(), "a telling from the first line is history");
    throws
}

#[test]
fn five_dice_of_one_effect_are_one_throw() {
    let mut throws = attached();
    let mut twice = rolled(p(1), 6, 5);
    twice.repeat = 2;
    let lines = vec![
        rolled(p(1), 6, 2),
        twice,
        rolled(p(1), 6, 6),
        rolled(p(1), 6, 1),
    ];
    hear(&mut throws, 2, 2, &lines);
    let thrown = throws.take().expect("a throw");
    assert_eq!((thrown.player, thrown.number), (p(1), 1));
    assert_eq!(
        thrown.what,
        What::Dice(Dice {
            sides: 6,
            results: vec![2, 5, 5, 6, 1],
            count: 5,
            sum: 19,
        })
    );
    assert!(throws.take().is_none());
}

#[test]
fn other_dice_other_players_and_later_frames_are_throws_of_their_own() {
    let mut throws = attached();
    let lines = vec![
        rolled(p(0), 20, 11),
        flipped(p(0), true),
        flipped(p(1), false),
        flipped(p(0), false),
    ];
    hear(&mut throws, 2, 2, &lines);
    let coins = |won: Vec<bool>, wins| {
        What::Coins(Coins {
            count: won.len() as u32,
            won,
            wins,
        })
    };
    let next = |throws: &mut Throws| throws.take().map(|t| (t.player, t.what));
    assert_eq!(
        next(&mut throws),
        Some((p(0), What::Dice(Dice::new(20, 11, 1))))
    );
    assert_eq!(next(&mut throws), Some((p(0), coins(vec![true, false], 1))));
    assert_eq!(next(&mut throws), Some((p(1), coins(vec![false], 0))));
    hear(&mut throws, 6, 3, &[rolled(p(0), 20, 4)]);
    hear(&mut throws, 7, 4, &[rolled(p(0), 20, 5)]);
    assert_eq!(throws.take().unwrap().number, 4);
    assert_eq!(throws.take().unwrap().number, 5);
}

#[test]
fn what_a_reconnect_tells_again_is_not_thrown_again() {
    let mut throws = attached();
    // The whole log in two parts: the second does not begin at nought and
    // still belongs to the telling, whose view it repeats.
    hear(&mut throws, 0, 9, &[rolled(p(0), 20, 3)]);
    hear(&mut throws, 1, 9, &[rolled(p(1), 20, 7)]);
    assert!(!throws.waits());
    // A question asked again tells nothing and makes nothing history.
    hear(&mut throws, 0, 10, &[]);
    hear(&mut throws, 2, 10, &[rolled(p(1), 20, 8)]);
    assert!(throws.waits());
}

#[test]
fn a_loop_neither_queues_without_end_nor_keeps_every_die() {
    let mut throws = attached();
    for turn in 0..50 {
        hear(
            &mut throws,
            2 + turn,
            2 + u64::from(turn),
            &[rolled(p(0), 6, 1)],
        );
    }
    let numbers: Vec<u64> = std::iter::from_fn(|| throws.take().map(|t| t.number)).collect();
    assert_eq!(numbers, [48, 49, 50], "the newest, in order");

    let mut storm = rolled(p(0), 6, 4);
    storm.repeat = 4000;
    hear(&mut throws, 60, 90, &[storm, rolled(p(0), 6, 6)]);
    let What::Dice(dice) = throws.take().unwrap().what else {
        panic!("dice")
    };
    assert_eq!(
        (dice.results.len(), dice.count, dice.sum),
        (RESULTS_CAP, 4001, 16_006)
    );
}

#[test]
fn a_planar_face_waits_once_even_when_the_retelling_is_split() {
    let mut throws = attached();
    let lines = PlanarFace::ALL.map(|face| entry(LogEvent::PlanarDieRolled { player: p(1), face }));
    hear(&mut throws, 0, 7, &lines[..1]);
    hear(&mut throws, 1, 7, &lines[1..]);
    assert!(!throws.waits());
    hear(&mut throws, 3, 8, &lines);
    for face in PlanarFace::ALL {
        assert!(throws.planar_waits());
        let thrown = throws.take().unwrap();
        assert_eq!((thrown.player, thrown.what), (p(1), What::Planar(face)));
    }
    assert!(!throws.planar_waits());
}

#[test]
fn a_throw_can_come_from_somewhere_else() {
    let mut throws = Throws::default();
    throws.throw(p(2), What::Planar(PlanarFace::Chaos));
    throws.throw(p(2), What::Planar(PlanarFace::Blank));
    assert_eq!(throws.take().unwrap().what, What::Planar(PlanarFace::Chaos));
    throws.clear();
    assert!(throws.take().is_none());
}
