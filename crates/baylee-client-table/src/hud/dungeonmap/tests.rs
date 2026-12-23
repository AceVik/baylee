use super::*;
use baylee_client_core::dungeonmap::{Traveller, walk};
use baylee_core::dungeon::Dungeon;
use baylee_core::ids::ObjectId;

fn page(shown: Shown, inner: f32, finger: Option<f32>) -> Page {
    Page {
        shown,
        player: PlayerId::new(0),
        question: None,
        decision: None,
        inner,
        finger,
        text: if finger.is_some_and(|tall| tall > 56.0) {
            1.32
        } else {
            1.0
        },
    }
}

fn walked(dungeon: Dungeon, room: u8) -> Shown {
    Shown::walked(&Traveller {
        player: PlayerId::new(0),
        dungeon,
        room,
        object: ObjectId::new(1, 0),
    })
}

fn asked(dungeon: Dungeon, here: u8, rooms: &[u8], chosen: Option<usize>) -> Page {
    let question = Question::Go(dungeon, rooms.to_vec());
    let here = Traveller {
        player: PlayerId::new(0),
        dungeon,
        room: here,
        object: ObjectId::new(1, 0),
    };
    Page {
        question: Some((question.clone(), chosen)),
        ..page(Shown::asked(&question, chosen, Some(here)), 1146.0, None)
    }
}

/// Lays `page` out by bevy with the shipped fonts.
fn laid_out(page: &Page) -> App {
    let (mut app, fonts) = crate::face::testing::layout_app();
    app.insert_resource(crate::Duel::default())
        .add_systems(Update, (walk_the_marker, read_the_room));
    let mut commands = app.world_mut().commands();
    let root = commands
        .spawn(Node {
            width: px(page.inner),
            ..default()
        })
        .id();
    let page = page.spawn(&mut commands, &fonts, None, Lang::En);
    commands.entity(root).add_child(page);
    app.world_mut().flush();
    app.update();
    app.update();
    app
}

fn size(node: &ComputedNode) -> Vec2 {
    node.size() * node.inverse_scale_factor
}

/// Every room's name stands inside its box, whole, at a table's width and at
/// a phone's, on every one of the four maps; and a finger hits every room.
#[test]
fn every_name_stands_in_its_room_at_every_size() {
    let squeezed = Some(83.0);
    for (inner, finger) in [
        (1146.0, None),
        (906.0, None),
        (794.0, Some(44.0)),
        (1146.0, squeezed),
    ] {
        for dungeon in Dungeon::EVERY {
            let mut app = laid_out(&page(walked(dungeon, 0), inner, finger));
            let mut rooms = app
                .world_mut()
                .query::<(&MapRoom, &ComputedNode, &Children)>();
            let mut count = 0;
            for (room, node, children) in rooms.iter(app.world()) {
                count += 1;
                let name = app.world().get::<ComputedNode>(children[0]).unwrap();
                let (outer, name) = (size(node), size(name));
                let what = format!("{} at {inner}: room {}", dungeon.name(), room.room);
                assert!(
                    name.x > 0.0 && name.x <= outer.x - 4.0 && name.y <= outer.y - 2.0,
                    "{what}: {name} in {outer}"
                );
                let least = finger.unwrap_or(44.0);
                assert!(outer.y >= least, "{what} is too low for a finger");
            }
            assert_eq!(count, dungeon.rooms().len());
        }
    }
}

/// The marker stands on the room it is said to, and the words say that room
/// until another is pointed at.
#[test]
fn the_marker_and_the_words_are_of_the_room_the_player_is_in() {
    let mut app = laid_out(&page(walked(Dungeon::Tomb, 3), 1146.0, None));
    let said = |app: &mut App| {
        let mut words = app.world_mut().query::<(&MapWords, &Text)>();
        words
            .iter(app.world())
            .map(|(_, text)| text.0.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(said(&mut app)[0], "Oubliette (here)");
    assert_eq!(said(&mut app)[1], Dungeon::Tomb.room_effects()[3]);
    let corner = app
        .world_mut()
        .query::<(&MapRoom, &Node)>()
        .iter(app.world())
        .find(|(room, _)| room.state == RoomState::Here)
        .map(|(room, node)| (room.room, node.left, node.top))
        .unwrap();
    let marker = app
        .world_mut()
        .query_filtered::<&Node, With<MapMarker>>()
        .single(app.world())
        .unwrap();
    let half = MARKER * 0.5;
    assert_eq!(corner.0, 3);
    let (Val::Px(x), Val::Px(y)) = (corner.1, corner.2) else {
        panic!("a room stands where it was measured");
    };
    assert_eq!((marker.left, marker.top), (px(x - half), px(y - half)));
    app.world_mut().resource_mut::<crate::Duel>().dungeons.read = Some(2);
    app.update();
    assert_eq!(said(&mut app)[0], "Sandfall Cell");
}

/// Exactly the asked rooms are answers, on the map and in the words below
/// it, each with its own number; the button is the shelf's.
#[test]
fn the_asked_rooms_are_the_answers_on_the_map() {
    for chosen in [None, Some(1)] {
        let mut app = laid_out(&asked(Dungeon::Undercity, 0, &[1, 2], chosen));
        let mut answers = app
            .world_mut()
            .query::<(&ChoiceButton, Option<&MapRoom>)>()
            .iter(app.world())
            .map(|(button, room)| (button.index, room.map(|room| (room.room, room.state))))
            .collect::<Vec<_>>();
        answers.sort_by_key(|(index, room)| (*index, room.is_none()));
        let second = if chosen.is_some() {
            RoomState::Chosen
        } else {
            RoomState::Offered
        };
        assert_eq!(
            answers,
            [
                (0, Some((1, RoomState::Offered))),
                (0, None),
                (1, Some((2, second))),
                (1, None),
            ]
        );
    }
}

/// A phone's sheet has no height for the words under the map: they stand
/// beside it where the dungeon leaves the width.
#[test]
fn a_phone_reads_the_asked_rooms_beside_the_map() {
    let phone = |dungeon, here, rooms: &[u8]| Page {
        inner: 776.0,
        finger: Some(44.0),
        ..asked(dungeon, here, rooms, None)
    };
    assert!(phone(Dungeon::LostMine, 1, &[3, 4]).aside());
    assert!(!phone(Dungeon::MadMage, 1, &[2, 3]).aside());
    assert!(!asked(Dungeon::LostMine, 1, &[3, 4], None).aside());
}

/// A table squeezed into a phone's window has some 340 of its pixels for the
/// page: the dungeons to enter stand beside the map, and every one of them is
/// a finger tall. Leafing through them moves nothing.
#[test]
fn a_squeezed_table_asks_for_the_dungeon_beside_the_map() {
    for chosen in [None, Some(0), Some(1), Some(2)] {
        let question = Question::Enter(Dungeon::ALL.to_vec());
        let page = Page {
            question: Some((question.clone(), chosen)),
            ..page(Shown::asked(&question, chosen, None), 1146.0, Some(83.0))
        };
        assert!(page.doors_aside());
        let mut app = laid_out(&page);
        let mut doors = app
            .world_mut()
            .query_filtered::<&ComputedNode, With<ChoiceButton>>();
        let tall: Vec<f32> = doors.iter(app.world()).map(|node| size(node).y).collect();
        assert_eq!(tall.len(), 3);
        assert!(tall.iter().all(|tall| *tall >= 83.0), "{tall:?}");
        let mut roots = app
            .world_mut()
            .query_filtered::<&ComputedNode, Without<ChildOf>>();
        let page = roots
            .iter(app.world())
            .map(size)
            .fold(Vec2::ZERO, Vec2::max);
        assert!(page.y <= 345.0, "{chosen:?}: {page}");
    }
}

#[test]
fn walking_a_map_goes_round() {
    assert_eq!(walk(Some(6), 7, true), Some(0));
    assert_eq!(walk(Some(0), 7, false), Some(6));
    assert_eq!(walk(None, 0, true), None);
}
