use super::*;
use crate::annotations::Bounds;
use crate::test_support::{ViewBuilder, token};
use RoomState::{Ahead, Chosen, Closed, Here, Next, Offered, Walked};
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

fn holds(outer: Bounds, inner: Bounds) -> bool {
    inner.min.cmpge(outer.min - 0.01).all() && inner.max.cmple(outer.max + 0.01).all()
}

/// Every window a map is laid out for: its size, and a finger's target in it.
const WINDOWS: [(Vec2, Option<f32>); 9] = [
    (Vec2::new(1280.0, 720.0), None),
    (Vec2::new(1440.0, 900.0), None),
    (Vec2::new(1920.0, 1080.0), None),
    (Vec2::new(1024.0, 768.0), None),
    (Vec2::new(844.0, 390.0), Some(44.0)),
    (Vec2::new(915.0, 412.0), Some(44.0)),
    (Vec2::new(640.0, 360.0), Some(44.0)),
    // A table squeezed into a phone's window of 844 by 390.
    (Vec2::new(1558.0, 720.0), Some(83.0)),
    // A touch screen as large as a table's.
    (Vec2::new(1280.0, 800.0), Some(44.0)),
];

/// Design 2.9.1: in every window the rooms stand clear of one another, of the
/// title and of the words, on the glass and on the paper; no way through a
/// room or across another, and every way runs to the right.
#[test]
fn no_map_crosses_a_line_or_covers_a_room() {
    for (window, finger) in WINDOWS {
        let asked = [false, true].map(|entering| Dungeon::EVERY.map(|of| (of, entering)));
        for (dungeon, entering) in asked.into_iter().flatten() {
            let paper = Paper::of(dungeon, window, finger, entering);
            let what = format!("{} at {window}", dungeon.name());
            let glass = Bounds {
                min: -paper.sheet.min,
                max: window - paper.sheet.min,
            };
            let least = finger.unwrap_or(44.0);
            let under = |room: u8| {
                let mut tile = paper.frame(room);
                tile.max.y += paper.name * 1.1;
                tile
            };
            for index in (0_u8..).take(paper.rooms.len()) {
                let room = paper.frame(index);
                assert!(holds(glass, under(index)), "{what}: room {index} is off");
                assert!(
                    (room.max - room.min).cmpge(Vec2::splat(least)).all(),
                    "{what}: a finger misses room {index}"
                );
                assert!(under(index).max.y < paper.strip.min.y, "{what}: {index}");
                // The cartouche's drawing ends in thin scrolls: a room may
                // come under its lowest fifth, never under the banner.
                let mut banner = paper.cartouche;
                banner.max.y -= (banner.max.y - banner.min.y) * 0.2;
                assert!(!room.overlaps(banner), "{what}: the title covers {index}");
                for other in (index + 1..).take(paper.rooms.len() - usize::from(index) - 1) {
                    assert!(
                        !under(index).overlaps(under(other)),
                        "{what}: rooms {index} and {other} overlap"
                    );
                }
            }
            assert!(
                paper.name_wide >= 58.0 * paper.unit,
                "{what}: no room for a name"
            );
            assert!(holds(glass, paper.strip), "{what}: the words are off");
            let pieces: Vec<_> = paper
                .ways
                .iter()
                .flat_map(|way| way.points.windows(2).map(|p| [p[0], p[1]]))
                .collect();
            for (index, piece) in pieces.iter().enumerate() {
                assert!(piece[1].x > piece[0].x, "{what}: a way runs back");
                for other in &pieces[index + 1..] {
                    assert!(!cross(*piece, *other), "{what}: two ways cross");
                }
                for room in (0_u8..).take(paper.rooms.len()) {
                    let middle = (piece[0] + piece[1]) * 0.5;
                    let room = paper.frame(room);
                    let inside = middle.cmpgt(room.min).all() && middle.cmplt(room.max).all();
                    assert!(!inside, "{what}: a way runs through a room");
                }
            }
        }
    }
}

/// Every room of every dungeon has its scene in the atlas, and no dungeon
/// shows one scene twice.
#[test]
fn every_room_has_a_scene_of_its_own() {
    for dungeon in Dungeon::EVERY {
        let mut cells: Vec<_> = (0_u8..)
            .take(dungeon.rooms().len())
            .map(|room| Kind::of(dungeon, room).cell())
            .collect();
        assert!(cells.iter().all(|[x, y]| *x < ATLAS[0] && *y < ATLAS[1]));
        cells.sort_unstable();
        cells.dedup();
        assert_eq!(cells.len(), dungeon.rooms().len(), "{}", dungeon.name());
    }
    assert_eq!(Kind::Throne.cell(), [5, 3]);
}

/// Of a walk nobody watched, only the rooms no route goes round are known.
#[test]
fn only_what_every_route_passes_is_certain() {
    assert_eq!(certain(Dungeon::LostMine, 0, 4), [0, 4]);
    assert_eq!(certain(Dungeon::LostMine, 0, 3), [0, 1, 3]);
    assert_eq!(certain(Dungeon::MadMage, 0, 8), [0, 1, 4, 7, 8]);
    assert_eq!(certain(Dungeon::Tomb, 0, 0), [0]);
}

#[test]
fn a_map_says_what_is_ahead_and_what_is_closed() {
    let mut shown = Shown {
        dungeon: Dungeon::LostMine,
        here: Some(1),
        route: vec![0, 1],
        others: Vec::new(),
        offered: Vec::new(),
        chosen: None,
    };
    let states = |shown: &Shown| (0..7).map(|room| shown.room(room)).collect::<Vec<_>>();
    assert_eq!(
        states(&shown),
        [Walked, Here, Closed, Next, Next, Closed, Ahead]
    );
    assert_eq!(
        [shown.way(1, 3), shown.way(3, 6), shown.way(0, 1)],
        [WayState::Open, WayState::Ahead, WayState::Walked]
    );
    assert_eq!(shown.way(0, 2), WayState::Closed);
    // Nobody stands in a mist.
    shown.others = vec![2];
    assert_eq!(shown.room(2), Walked);
    shown.others.clear();
    shown.offered = vec![3, 4];
    assert_eq!(
        states(&shown),
        [Walked, Here, Closed, Offered, Offered, Closed, Ahead]
    );
    // The answer closes what it gives up.
    shown.chosen = Some(4);
    assert_eq!(
        states(&shown),
        [Walked, Here, Closed, Offered, Chosen, Closed, Ahead]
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
    // Nobody is in it yet: the entrance is the next room, the rest is mist.
    let door = Shown::asked(&dungeons, None, None);
    assert_eq!([door.room(0), door.room(1)], [Next, Ahead]);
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
    assert_eq!((walk.from, walk.along(), walk.pulse()), (1, 0.0, 0.0));
    walks.tick(WALK * 0.5);
    assert!((walks.of(me).unwrap().along() - 0.5).abs() < 1e-4);
    assert!(walks.of(me).unwrap().pulse() > 0.99, "brightest half way");
    walks.tick(WALK);
    assert!((walks.of(me).unwrap().along() - 1.0).abs() < 1e-6);
    assert!((0.0..1e-6).contains(&walks.of(me).unwrap().pulse()));
    walks.tick(LIT);
    assert!(walks.is_empty());
    // Another dungeon is entered, not walked to.
    told(&mut walks, "Tomb of Annihilation");
    assert!(walks.is_empty());
}

/// The route is what was watched; joined in the middle, it is what is
/// certain, and it grows from there.
#[test]
fn a_route_is_remembered_and_never_made_up() {
    let mut view = ViewBuilder::new(2).build();
    let mut walks = Walks::default();
    let mut route = |walks: &mut Walks, name: &str| {
        in_a_dungeon(&mut view, 0, name);
        walks.read(&view);
        walks.route(&travellers(&view)[0])
    };
    let mine = |room: &str| format!("Lost Mine of Phandelver — {room}");
    assert_eq!(route(&mut walks, &mine("Dark Pool")), [0, 4], "joined late");
    let watched = &mut Walks::default();
    assert_eq!(route(watched, &mine("Cave Entrance")), [0]);
    assert_eq!(route(watched, &mine("Mine Tunnels")), [0, 2]);
    assert_eq!(route(watched, &mine("Dark Pool")), [0, 2, 4]);
    assert_eq!(route(watched, &mine("Dark Pool")), [0, 2, 4]);
    // A replay turned back tells it afresh.
    assert_eq!(route(watched, &mine("Goblin Lair")), [0, 1]);
    // A view left out in between hides which way was taken.
    assert_eq!(route(&mut Walks::default(), &mine("Cave Entrance")), [0]);
}

#[test]
fn a_figure_is_told_by_its_colour_and_by_its_sign() {
    let of = |player: u8, name: &str| (PlayerId::new(player), name.to_owned());
    assert_eq!(
        signs(&[of(0, "Du"), of(1, "ösi"), of(2, "Solide1"), of(3, "dora")]),
        ["1", "Ö", "S", "4"]
    );
    assert_eq!(signs(&[of(4, "…")]), ["5"], "a name without a letter");
    let reader = PlayerId::new(5);
    let mut colours: Vec<_> = (0..8)
        .filter(|seat| *seat != 5)
        .map(|seat| colour(reader, PlayerId::new(seat), 8))
        .collect();
    assert_eq!(
        colour(reader, PlayerId::new(6), 8),
        colours[5],
        "the next in turn"
    );
    assert_eq!(colours[5], [0.34, 0.71, 0.91]);
    colours.sort_by(|a, b| a.partial_cmp(b).unwrap());
    colours.dedup();
    assert_eq!(colours.len(), 7);
}

#[test]
fn progress_counts_the_steps_and_not_the_rooms() {
    assert_eq!(progress(Dungeon::LostMine, 0), (1, 4));
    assert_eq!(progress(Dungeon::LostMine, 4), (3, 4));
    assert_eq!(progress(Dungeon::MadMage, 8), (7, 7));
}
