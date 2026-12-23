use super::*;
use crate::test_support::{ViewBuilder, token};
use RoomState::{Ahead, Chosen, Closed, Here, Offered};
use baylee_core::mana::ManaCost;

fn counts(dungeon: Dungeon) -> Vec<(usize, usize)> {
    columns(dungeon)
        .iter()
        .map(|cells| {
            let rooms = cells
                .iter()
                .filter(|cell| matches!(cell, Cell::Room(_)))
                .count();
            (rooms, cells.len() - rooms)
        })
        .collect()
}

#[test]
fn every_dungeon_stands_in_columns_by_the_one_rule() {
    let plain = |rooms: &[usize]| rooms.iter().map(|&n| (n, 0)).collect::<Vec<_>>();
    assert_eq!(counts(Dungeon::LostMine), plain(&[1, 2, 3, 1]));
    assert_eq!(counts(Dungeon::MadMage), plain(&[1, 1, 2, 1, 2, 1, 1]));
    assert_eq!(counts(Dungeon::Undercity), plain(&[1, 2, 3, 2, 1]));
    // The Oubliette leads past the third column to the last room.
    assert_eq!(counts(Dungeon::Tomb), [(1, 0), (2, 0), (1, 1), (1, 0)]);
}

/// Whether the open segments `a` and `b` cross.
fn cross(a: [Vec2; 2], b: [Vec2; 2]) -> bool {
    let side = |line: [Vec2; 2], point: Vec2| (line[1] - line[0]).perp_dot(point - line[0]);
    side(a, b[0]) * side(a, b[1]) < -1e-3 && side(b, a[0]) * side(b, a[1]) < -1e-3
}

/// Acceptance C5.1: at every window, no box over another or past the paper,
/// no way through a room or another way, and every way runs to the right.
#[test]
fn no_map_crosses_a_line_or_covers_a_room() {
    for (inner, scale) in [
        (1112.0, Scale::TABLE),
        (840.0, Scale::TABLE),
        (796.0, Scale::PHONE),
        (640.0, Scale::PHONE),
    ] {
        for dungeon in Dungeon::EVERY {
            let chart = Chart::of(dungeon, inner, scale);
            let what = format!("{} on {inner}", dungeon.name());
            assert!(chart.size.x <= inner + 0.01, "{what} is too wide");
            for (index, room) in chart.rooms.iter().enumerate() {
                assert!(
                    room.min.cmpge(Vec2::splat(-0.01)).all()
                        && room.max.cmple(chart.size + 0.01).all(),
                    "{what}: room {index} is off the paper"
                );
                let size = room.max - room.min;
                assert!(size.y >= 44.0, "{what}: a finger misses room {index}");
                assert!(size.x <= WIDE + 0.01);
                if inner > 790.0 {
                    assert!(size.x >= NARROW, "{what}: {} px for a name", size.x);
                }
                for other in &chart.rooms[index + 1..] {
                    assert!(!room.overlaps(*other), "{what}: two rooms overlap");
                }
            }
            let pieces: Vec<_> = chart
                .ways
                .iter()
                .flat_map(|way| way.points.windows(2).map(|p| [p[0], p[1]]))
                .collect();
            for (index, piece) in pieces.iter().enumerate() {
                assert!(piece[1].x > piece[0].x, "{what}: a way runs back");
                for other in &pieces[index + 1..] {
                    assert!(!cross(*piece, *other), "{what}: two ways cross");
                }
                for room in &chart.rooms {
                    let middle = (piece[0] + piece[1]) * 0.5;
                    let inside = middle.cmpgt(room.min).all() && middle.cmplt(room.max).all();
                    assert!(!inside, "{what}: a way runs through a room");
                }
            }
        }
    }
}

#[test]
fn a_map_says_what_is_ahead_and_what_is_closed() {
    let mut shown = Shown {
        dungeon: Dungeon::LostMine,
        here: Some(1),
        offered: Vec::new(),
        chosen: None,
    };
    let states = |shown: &Shown| (0..7).map(|room| shown.room(room)).collect::<Vec<_>>();
    assert_eq!(
        states(&shown),
        [Closed, Here, Closed, Ahead, Ahead, Closed, Ahead]
    );
    assert_eq!(
        [shown.way(1, 3), shown.way(3, 6), shown.way(0, 1)],
        [WayState::Open, WayState::Ahead, WayState::Closed]
    );
    shown.offered = vec![3, 4];
    assert_eq!(
        states(&shown),
        [Closed, Here, Closed, Offered, Offered, Closed, Ahead]
    );
    // The answer closes what it gives up.
    shown.chosen = Some(4);
    assert_eq!(
        states(&shown),
        [Closed, Here, Closed, Offered, Chosen, Closed, Ahead]
    );
    assert_eq!(
        [shown.way(1, 3), shown.way(1, 4), shown.way(3, 6)],
        [WayState::Closed, WayState::Open, WayState::Closed]
    );
    assert_eq!(shown.heading(1, Lang::En), "Goblin Lair (here)");
    assert_eq!(shown.heading(3, Lang::En), "Storeroom");
}

fn option(index: u32, kind: CastModeKind) -> CastModeDesc {
    CastModeDesc {
        index,
        kind,
        cost: ManaCost::ZERO,
    }
}

#[test]
fn the_engines_question_is_asked_on_the_map() {
    let go = |dungeon, room| CastModeKind::DungeonRoom { dungeon, room };
    let rooms = Question::of(&[
        option(0, go(Dungeon::Tomb, 1)),
        option(1, go(Dungeon::Tomb, 3)),
    ])
    .expect("a fork");
    assert_eq!(rooms, Question::Go(Dungeon::Tomb, vec![1, 3]));
    assert_eq!(rooms.place(1), Some("Oubliette"));
    // Nothing is taken until a key or a press takes it, the first one first.
    assert_eq!(rooms.step(None, false), Some(0));
    assert_eq!(rooms.step(Some(0), false), Some(1));
    assert_eq!(rooms.step(Some(1), true), Some(0));
    let dungeons = Question::of(&[
        option(0, CastModeKind::Dungeon(Dungeon::LostMine)),
        option(1, CastModeKind::Dungeon(Dungeon::MadMage)),
    ])
    .expect("three to choose from");
    assert_eq!(dungeons.place(1), Some("Dungeon of the Mad Mage"));
    assert_eq!(
        [None, Some(1)].map(|chosen| Shown::asked(&dungeons, chosen, None).dungeon),
        [Dungeon::LostMine, Dungeon::MadMage]
    );
    // Any other choice, and a room no such dungeon has, are no map's.
    assert_eq!(Question::of(&[option(0, CastModeKind::Normal)]), None);
    assert_eq!(Question::of(&[option(0, go(Dungeon::Tomb, 9))]), None);
}

fn in_a_dungeon(view: &mut PlayerView, seat: u8, name: &str) {
    let mut card = token(900 + u32::from(seat), seat, name, 0, 0);
    card.types = TypeSet::DUNGEON;
    view.command[usize::from(seat)] = vec![card];
}

#[test]
fn everybody_in_a_dungeon_is_told_the_reader_first() {
    let mut view = ViewBuilder::new(8).build();
    assert!(travellers(&view).is_empty());
    view.seat = PlayerId::new(5);
    in_a_dungeon(&mut view, 1, "Undercity — Forge");
    in_a_dungeon(&mut view, 5, "Tomb of Annihilation — Oubliette");
    in_a_dungeon(&mut view, 7, "Lost Mine of Phandelver");
    let told: Vec<_> = travellers(&view)
        .iter()
        .map(|at| (at.player.get(), at.dungeon, at.room))
        .collect();
    assert_eq!(
        told,
        [
            (5, Dungeon::Tomb, 3),
            (7, Dungeon::LostMine, 0),
            (1, Dungeon::Undercity, 1)
        ]
    );
}

#[test]
fn a_marker_walks_only_when_it_has_moved() {
    let mut view = ViewBuilder::new(2).build();
    let me = PlayerId::new(0);
    let mut walks = Walks::default();
    let mut told = |walks: &mut Walks, name: &str| {
        in_a_dungeon(&mut view, 0, name);
        walks.read(&view);
    };
    told(&mut walks, "Undercity — Forge");
    assert!(walks.is_empty(), "the first view moved nothing");
    told(&mut walks, "Undercity — Arena");
    let walk = walks.of(me).expect("it moved");
    assert_eq!((walk.from, walk.along()), (1, 0.0));
    walks.tick(WALK * 0.5);
    assert!((walks.of(me).unwrap().along() - 0.5).abs() < 1e-4);
    walks.tick(WALK);
    assert!((walks.of(me).unwrap().along() - 1.0).abs() < 1e-6);
    walks.tick(LIT);
    assert!(walks.is_empty());
    // Another dungeon is entered, not walked to.
    told(&mut walks, "Tomb of Annihilation");
    assert!(walks.is_empty());
}
