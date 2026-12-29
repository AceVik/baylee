use super::draw::{Pen, beside};
use super::sheet::{Blank, DungeonSheet, Hold, reading};
use super::*;
use crate::hud::ledge::Controls;
use crate::hud::{ChoiceButton, MenuButton, PromptButton};
use baylee_client_core::dungeonmap::walk;
use baylee_client_core::test_support::{ViewBuilder, token};
use baylee_core::dungeon::Dungeon;
use baylee_core::ids::ObjectId;
use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeDesc, CastModeKind, Pending};

const TABLE: Vec2 = Vec2::new(1280.0, 720.0);
/// A window, and the finger that answers in it: a table's at three sizes, a
/// phone's, and a table squeezed into a phone's.
const WINDOWS: [(Vec2, bool, f32); 5] = [
    (TABLE, false, 1.0),
    (Vec2::new(1920.0, 1080.0), false, 1.0),
    (Vec2::new(1024.0, 768.0), false, 1.0),
    (Vec2::new(844.0, 390.0), true, 1.0),
    (Vec2::new(1558.0, 720.0), true, 0.5417),
];

/// A table of `seats` with `(seat, dungeon, room)` in dungeons, asked
/// `kinds` where any are given.
fn table(seats: u8, walkers: &[(u8, Dungeon, u8)], kinds: &[CastModeKind]) -> crate::Duel {
    let mut duel = crate::Duel::default();
    let mut view = ViewBuilder::new(seats).build();
    for &(seat, dungeon, room) in walkers {
        let name = match dungeon.room_name(room) {
            Some(room_name) if room > 0 => format!("{} — {room_name}", dungeon.name()),
            _ => dungeon.name().to_owned(),
        };
        let mut card = token(90 + u32::from(seat), seat, &name, 0, 0);
        card.types = TypeSet::DUNGEON;
        view.command[usize::from(seat)] = vec![card];
    }
    duel.receive_view(view);
    if !kinds.is_empty() {
        duel.receive_choice(Pending::ChooseCastMode {
            player: PlayerId::new(0),
            object: ObjectId::new(90, 0),
            options: (0..)
                .zip(kinds)
                .map(|(index, kind)| CastModeDesc {
                    index,
                    kind: *kind,
                    cost: ManaCost::ZERO,
                })
                .collect(),
        });
    }
    duel
}

fn go(dungeon: Dungeon, rooms: &[u8]) -> Vec<CastModeKind> {
    let kind = |room: &u8| CastModeKind::DungeonRoom {
        dungeon,
        room: *room,
    };
    rooms.iter().map(kind).collect()
}

fn choose(duel: &mut crate::Duel, index: usize) {
    duel.interaction.as_mut().unwrap().choose_index(index);
}

/// The sheet `duel` shows in a window, laid out by bevy with the shipped
/// fonts. Its pictures are left blank: every one has a box of its own, and
/// decoding them for every map takes minutes.
fn drawn(duel: crate::Duel, (window, finger, scale): (Vec2, bool, f32)) -> App {
    let (mut app, fonts) = crate::face::testing::layout_app();
    let hold = Hold {
        window,
        touch: finger.then(|| Controls::touch(scale)),
        prefs: None,
        pad: None,
    };
    let read = reading(&duel, Lang::En, hold).expect("a map stands");
    let art = art::MapArt::default();
    app.insert_resource(duel)
        .add_systems(Update, (walk_the_marker, read_the_room));
    let mut commands = app.world_mut().commands();
    let root = commands
        .spawn(Node {
            width: px(window.x),
            height: px(window.y),
            ..default()
        })
        .id();
    let sheet = Pen {
        commands: &mut commands,
        fonts: &fonts,
        art: &art,
        reading: &read,
    }
    .sheet(0.0);
    commands.entity(root).add_child(sheet);
    app.world_mut().flush();
    app.update();
    app.update();
    app
}

/// The boxes of everything with `C`, in the window.
fn boxes<C: Component>(app: &mut App) -> Vec<(Entity, Rect)> {
    app.world_mut()
        .query_filtered::<(Entity, &ComputedNode, &UiGlobalTransform), With<C>>()
        .iter(app.world())
        .map(|(entity, node, at)| {
            let scale = node.inverse_scale_factor;
            let rect = Rect::from_center_size(at.translation * scale, node.size() * scale);
            (entity, rect)
        })
        .collect()
}

fn within(outer: Rect, inner: Rect) -> bool {
    inner.min.cmpge(outer.min - 0.6).all() && inner.max.cmple(outer.max + 0.6).all()
}

fn apart(a: Rect, b: Rect) -> bool {
    a.intersect(b).is_empty() || a.intersect(b).size().cmple(Vec2::splat(0.6)).any()
}

/// Design 2.9.1 and C5.1: in every window every name of all four dungeons,
/// the title and the words of the longest room are whole, inside the window,
/// and none lies on a room or on another; and a finger hits every room.
#[test]
fn every_word_on_the_map_is_whole_and_in_nobodys_way() {
    for at in WINDOWS {
        for dungeon in Dungeon::EVERY {
            let longest = (0_u8..)
                .zip(dungeon.room_effects())
                .max_by_key(|(_, said)| said.len())
                .map_or(0, |(room, _)| room);
            let duel = table(2, &[(0, dungeon, longest)], &[]);
            let mut duel = duel;
            duel.dungeons.open = Some(PlayerId::new(0));
            let mut app = drawn(duel, at);
            let what = format!("{} at {}", dungeon.name(), at.0);
            let rooms = boxes::<MapRoom>(&mut app);
            assert_eq!(rooms.len(), dungeon.rooms().len());
            let least = if at.1 { 44.0 / at.2 } else { 44.0 };
            for (_, room) in &rooms {
                assert!(
                    room.size().cmpge(Vec2::splat(least)).all(),
                    "{what}: {room:?}"
                );
            }
            let glass = Rect::from_corners(Vec2::ZERO, at.0);
            let texts: Vec<_> = boxes::<Text>(&mut app)
                .into_iter()
                .map(|(entity, rect)| (app.world().get::<Text>(entity).unwrap().0.clone(), rect))
                .filter(|(said, _)| said.chars().count() > 1)
                .collect();
            for (index, (said, rect)) in texts.iter().enumerate() {
                assert!(
                    rect.width() > 4.0 && within(glass, *rect),
                    "{what}: {said:?} {rect:?}"
                );
                for (_, room) in &rooms {
                    assert!(apart(*rect, *room), "{what}: {said:?} lies on a room");
                }
                for (other, at) in &texts[index + 1..] {
                    assert!(apart(*rect, *at), "{what}: {said:?} lies on {other:?}");
                }
            }
        }
    }
}

/// The figure stands on the room it is said to be in, the words say that
/// room until another is pointed at or read, and the ring stands round the
/// one that is read.
#[test]
fn the_figure_and_the_words_are_of_the_room_the_player_is_in() {
    let mut duel = table(2, &[(0, Dungeon::Tomb, 3)], &[]);
    duel.dungeons.open = Some(PlayerId::new(0));
    let mut app = drawn(duel, WINDOWS[0]);
    let said = |app: &mut App| {
        let mut words = app.world_mut().query::<(&MapWords, &Text)>();
        let mut words: Vec<_> = words
            .iter(app.world())
            .map(|(words, text)| (words.effect, text.0.clone()))
            .collect();
        words.sort();
        words.into_iter().map(|(_, said)| said).collect::<Vec<_>>()
    };
    assert_eq!(
        said(&mut app),
        ["Oubliette (here)", Dungeon::Tomb.room_effects()[3]]
    );
    let room = |app: &mut App, room: u8| {
        boxes::<MapRoom>(app)
            .into_iter()
            .find(|(at, _)| app.world().get::<MapRoom>(*at).unwrap().room == room)
            .unwrap()
            .1
    };
    let figure = boxes::<MapMarker>(&mut app)[0].1;
    let oubliette = room(&mut app, 3);
    assert!((figure.center().x - oubliette.min.x).abs() < oubliette.width() * 0.2);
    assert!((figure.max.y - oubliette.max.y).abs() < 8.0, "on its feet");
    app.world_mut().resource_mut::<crate::Duel>().dungeons.read = Some(2);
    app.update();
    app.update();
    assert_eq!(said(&mut app)[0], "Sandfall Cell");
    let ring = boxes::<MapCursor>(&mut app)[0].1;
    assert!(within(ring, room(&mut app, 2)), "{ring:?}");
}

/// Exactly the asked rooms are answers, on the map and in the words below
/// it; the button that enters stands on the paper once one is taken, and only
/// then.
#[test]
fn the_asked_rooms_are_the_answers_on_the_map() {
    for chosen in [None, Some(1)] {
        for at in WINDOWS {
            let kinds = go(Dungeon::Undercity, &[1, 2]);
            let mut duel = table(2, &[(0, Dungeon::Undercity, 0)], &kinds);
            if let Some(index) = chosen {
                choose(&mut duel, index);
            }
            let mut app = drawn(duel, at);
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
            let enter = boxes::<PromptButton>(&mut app);
            assert_eq!(enter.len(), usize::from(chosen.is_some()));
            let glass = Rect::from_corners(Vec2::ZERO, at.0);
            for (_, pressed) in enter.iter().chain(&boxes::<ChoiceButton>(&mut app)) {
                assert!(within(glass, *pressed), "{}: {pressed:?}", at.0);
            }
        }
    }
}

/// Asked which dungeon to enter, the three stand as answers under the map of
/// the one taken, none covering a room; a finger hits each.
#[test]
fn the_dungeon_to_enter_is_chosen_under_its_map() {
    for at in WINDOWS {
        let mut stood: Option<Vec<Rect>> = None;
        for chosen in [None, Some(0), Some(1), Some(2)] {
            let mut duel = table(2, &[], &Dungeon::ALL.map(CastModeKind::Dungeon));
            if let Some(index) = chosen {
                choose(&mut duel, index);
            }
            let mut app = drawn(duel, at);
            let doors = boxes::<ChoiceButton>(&mut app);
            assert_eq!(doors.len(), 3, "the rooms answer nothing yet");
            assert!(boxes::<MapMarker>(&mut app).is_empty());
            let shown = Dungeon::ALL[chosen.unwrap_or(0)];
            let rooms = boxes::<MapRoom>(&mut app);
            assert_eq!(rooms.len(), shown.rooms().len());
            let glass = Rect::from_corners(Vec2::ZERO, at.0);
            for (_, door) in &doors {
                assert!(within(glass, *door), "{}: {door:?}", at.0);
                assert!(!at.1 || door.height() >= 44.0 / at.2 - 0.6, "{door:?}");
                assert!(rooms.iter().all(|(_, room)| apart(*door, *room)));
                if !at.1 {
                    // Clear of the torn edge.
                    let paper = Paper::of(shown, at.0, None, true).sheet;
                    let share = (door.max.y - paper.min.y) / (paper.max.y - paper.min.y);
                    assert!(share < 0.88, "{}: {door:?} is on the edge", at.0);
                }
            }
            // The dungeons stand still under the finger that takes one.
            let doors: Vec<Rect> = doors.into_iter().map(|(_, door)| door).collect();
            let stood = stood.get_or_insert_with(|| doors.clone());
            let still = |(a, b): (&Rect, &Rect)| a.center().distance(b.center()) < 0.6;
            assert!(stood.iter().zip(&doors).all(still), "{}: {doors:?}", at.0);
        }
    }
}

/// Eight seats in one dungeon are eight figures and eight tags in every
/// window, every tag clear of the title and of every room.
#[test]
fn a_table_of_eight_is_eight_figures_and_eight_tags() {
    for at in WINDOWS {
        let walkers: Vec<_> = (0..8).map(|seat| (seat, Dungeon::LostMine, 3)).collect();
        let mut duel = table(8, &walkers, &[]);
        duel.dungeons.open = Some(PlayerId::new(0));
        let mut app = drawn(duel, at);
        assert_eq!(boxes::<MapMarker>(&mut app).len(), 8);
        let tags = boxes::<DungeonChip>(&mut app);
        assert_eq!(tags.len(), 8);
        let rooms = boxes::<MapRoom>(&mut app);
        let glass = Rect::from_corners(Vec2::ZERO, at.0);
        for (index, (_, tag)) in tags.iter().enumerate() {
            assert!(within(glass, *tag), "{}: {tag:?}", at.0);
            assert!(!at.1 || tag.height() >= 44.0 / at.2 - 0.6);
            assert!(rooms.iter().all(|(_, room)| apart(*tag, *room)), "{}", at.0);
            assert!(
                tags[index + 1..]
                    .iter()
                    .all(|(_, other)| apart(*tag, *other))
            );
        }
    }
    // The first two stand at the scene's lower corners, the next beside them.
    assert!(beside(0, 0.7) < beside(2, 0.7) && beside(3, 0.7) < beside(1, 0.7));
}

/// A figure walks the passages, not the straight line, and ends where it
/// stands.
#[test]
fn a_figure_walks_along_the_passages() {
    let bent = [Vec2::ZERO, Vec2::new(30.0, 40.0), Vec2::new(80.0, 40.0)];
    assert_eq!(along(&bent, 0.0), Vec2::new(-80.0, -40.0));
    assert!(along(&bent, 0.5).distance(Vec2::new(-50.0, 0.0)) < 1e-3);
    assert!(along(&bent, 1.0).length() < 1e-3);
    assert_eq!(along(&[], 0.4), Vec2::ZERO);
}

/// Another dungeon's map comes up through blank paper, so the three to
/// choose from are seen to be three; with reduced motion it is there at once.
#[test]
fn another_dungeon_comes_up_through_the_paper() {
    use std::time::Duration;
    for still in [false, true] {
        let mut app = sheet_app(table(2, &[], &Dungeon::ALL.map(CastModeKind::Dungeon)));
        if still {
            let mut prefs = crate::prefs::Prefs::default();
            prefs.edit().reduce_motion = true;
            app.insert_resource(prefs);
        }
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(40),
        ));
        // The first map comes up out of blank paper too.
        for _ in 0..5 {
            app.update();
        }
        let rooms = |app: &mut App| boxes::<MapRoom>(app).len();
        let blank = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&ImageNode, With<Blank>>()
                .single(app.world())
                .unwrap()
                .color
                .alpha()
        };
        let [mine, mage] = [Dungeon::ALL[0], Dungeon::ALL[1]].map(|of| of.rooms().len());
        assert_eq!((rooms(&mut app), blank(&mut app)), (mine, 0.0));
        choose(&mut app.world_mut().resource_mut::<crate::Duel>(), 1);
        app.update();
        if still {
            assert_eq!((rooms(&mut app), blank(&mut app)), (mage, 0.0));
            continue;
        }
        assert_eq!(rooms(&mut app), mine, "the old map goes under first");
        assert!(blank(&mut app) > 0.2);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(rooms(&mut app), mage);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(blank(&mut app), 0.0);
    }
}

/// `duel` at a table's window with the sheet's own system.
fn sheet_app(duel: crate::Duel) -> App {
    let (mut app, fonts) = crate::face::testing::layout_app();
    app.insert_resource(fonts)
        .init_resource::<art::MapArt>()
        .insert_resource(duel)
        .init_resource::<crate::settings::ClientSettings>()
        .add_systems(Update, sheet::sync);
    app.world_mut().spawn(crate::hud::HudRoot);
    app
}

/// A map put away is no map from that frame on: nothing on it can be pressed
/// while it fades, and it is gone soon after. With reduced motion it goes at
/// once.
#[test]
fn a_map_put_away_fades_and_takes_no_press() {
    for still in [false, true] {
        let mut duel = table(2, &[(1, Dungeon::Undercity, 1)], &[]);
        duel.dungeons.open = Some(PlayerId::new(1));
        let mut app = sheet_app(duel);
        let mut prefs = crate::prefs::Prefs::default();
        prefs.edit().reduce_motion = still;
        app.insert_resource(prefs)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(30),
            ))
            .add_systems(Update, motion::close_the_map.after(sheet::sync));
        // The sheets, what takes a press and the parts still standing.
        let count = |app: &mut App| {
            let world = app.world_mut();
            let mut sheets = world.query_filtered::<(), With<DungeonSheet>>();
            let mut parts = world.query::<(&motion::Part, Option<&Pickable>)>();
            let mut buttons = world.query::<&MenuButton>();
            let taking = parts
                .iter(world)
                .filter(|(_, at)| at.is_none_or(|at| at.is_hoverable));
            let taking = taking.count() + buttons.iter(world).count();
            (
                sheets.iter(world).count(),
                taking,
                parts.iter(world).count(),
            )
        };
        for _ in 0..12 {
            app.update();
        }
        let (sheets, taking, parts) = count(&mut app);
        assert!(sheets == 1 && taking > 0 && parts == 5);
        app.world_mut().resource_mut::<crate::Duel>().dungeons.open = None;
        app.update();
        assert_eq!(count(&mut app), (0, 0, if still { 0 } else { 5 }));
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(count(&mut app), (0, 0, 0));
    }
}

/// The sheet of a new question is written on with its own answers: none of
/// the last one's buttons stays, so one still held in a finger is gone when
/// the finger lifts.
#[test]
fn a_new_question_leaves_no_button_of_the_last() {
    let asks = |rooms: &[u8]| {
        table(
            2,
            &[(0, Dungeon::Undercity, 0)],
            &go(Dungeon::Undercity, rooms),
        )
    };
    let mut app = sheet_app(asks(&[1, 2]));
    app.update();
    let buttons = |app: &mut App| -> Vec<Entity> {
        let mut buttons = app
            .world_mut()
            .query_filtered::<Entity, With<ChoiceButton>>();
        buttons.iter(app.world()).collect()
    };
    let old = buttons(&mut app);
    assert_eq!(old.len(), 4, "two rooms, on the map and in the strip");
    let mut duel = app.world_mut().resource_mut::<crate::Duel>();
    let pending = asks(&[3, 4]).interaction.unwrap().pending().clone();
    duel.receive_choice(pending);
    app.update();
    let new = buttons(&mut app);
    assert_eq!(new.len(), 4);
    assert!(new.iter().all(|button| !old.contains(button)));
}

#[test]
fn walking_a_map_goes_round() {
    assert_eq!(walk(Some(6), 7, true), Some(0));
    assert_eq!(walk(Some(0), 7, false), Some(6));
    assert_eq!(walk(None, 0, true), None);
}

#[derive(Resource)]
struct Changes(u8);

/// A map opened to look goes away for this seat's own next question, whatever
/// it is, and stays for a question sent again, for somebody else's and for
/// one the standing orders have answered.
#[test]
fn an_open_map_makes_way_for_a_question_of_this_seats() {
    use baylee_engine::choice::YesNoPrompt;
    let asks = |player: u8| Pending::YesNo {
        player: PlayerId::new(player),
        prompt: YesNoPrompt::MayDo,
        source: None,
    };
    let mut duel = table(3, &[(2, Dungeon::Undercity, 1)], &[]);
    duel.receive_choice(asks(0));

    let mut app = sheet_app(duel);
    let stands = |app: &mut App, change: &dyn Fn(&mut crate::Duel)| {
        change(&mut app.world_mut().resource_mut::<crate::Duel>());
        app.update();
        let mut sheets = app
            .world_mut()
            .query_filtered::<Entity, With<DungeonSheet>>();
        let drawn = sheets.iter(app.world()).count() == 1;
        let open = app.world().resource::<crate::Duel>().dungeons.open;
        assert_eq!(drawn, open.is_some());
        drawn
    };
    let look = |duel: &mut crate::Duel| duel.dungeons.open = Some(PlayerId::new(2));
    app.update();
    // At rest the sheet leaves the duel alone, whose readers run on a change.
    app.add_systems(
        PostUpdate,
        |duel: Res<crate::Duel>, mut seen: ResMut<Changes>| seen.0 += u8::from(duel.is_changed()),
    )
    .insert_resource(Changes(0));
    // A system's first run sees everything as changed.
    app.update();
    app.insert_resource(Changes(0));
    app.update();
    assert_eq!(app.world().resource::<Changes>().0, 0, "a table at rest");
    assert!(stands(&mut app, &look), "opened over a standing question");
    assert!(stands(&mut app, &|duel| duel.receive_choice(asks(0))));
    assert!(stands(&mut app, &|duel| duel.receive_choice(asks(1))));
    assert!(stands(&mut app, &|duel| {
        duel.receive_choice(asks(0));
        duel.interaction = None;
    }));
    assert!(!stands(&mut app, &|duel| duel.receive_choice(asks(0))));
}
