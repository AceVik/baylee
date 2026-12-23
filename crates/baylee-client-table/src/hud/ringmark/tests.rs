use super::*;
use crate::hud::Hint;
use baylee_client_core::test_support::ViewBuilder;

/// A table of `seats`, each at the seat's own count.
fn table(app: &mut App, counts: &[u8]) {
    let mut view = ViewBuilder::new(u8::try_from(counts.len()).unwrap()).build();
    for (seat, count) in view.seats.iter_mut().zip(counts) {
        seat.ring_temptations = *count;
    }
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .receive_view(view);
}

/// A plate and a chip of every seat, each with its mark and its number, the
/// plates `down` from the window's top.
fn stage(seats: u8, down: f32) -> App {
    let (mut app, _) = crate::face::testing::layout_app();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(5),
    ))
    .insert_resource(crate::Duel::default())
    .init_resource::<crate::prefs::Prefs>()
    .add_systems(Startup, hang_the_picture)
    .add_systems(Update, show_the_temptation);
    let mut commands = app.world_mut().commands();
    for (chip, top) in [(false, down), (true, down + 300.0)] {
        let row = commands
            .spawn(Node {
                position_type: PositionType::Absolute,
                top: px(top),
                left: px(150),
                column_gap: px(60),
                ..default()
            })
            .id();
        for seat in 0..seats {
            let player = PlayerId::new(seat);
            let plate = commands
                .spawn((Node::default(), Hint(String::new()), HintSeat(player)))
                .id();
            let mark = mark(
                &mut commands,
                player,
                2,
                16.0,
                chip.then(|| UiRect::right(px(2))),
            );
            commands.entity(plate).add_child(mark);
            if !chip {
                commands.spawn((RingNumber(player), Text::new("3"), ChildOf(plate)));
            }
            commands.entity(row).add_child(plate);
        }
    }
    app.world_mut().flush();
    app.update();
    app.update();
    app
}

fn forward(app: &mut App, seconds: f32) {
    let mut duel = app.world_mut().resource_mut::<crate::Duel>();
    duel.ring_signs.tick(seconds);
    app.update();
    app.update();
}

fn growing(app: &mut App) -> Vec<PlayerId> {
    let mut rings: Vec<_> = app
        .world_mut()
        .query::<&Growing>()
        .iter(app.world())
        .map(|ring| ring.player)
        .collect();
    rings.sort_unstable();
    rings
}

fn lit(app: &mut App) -> Vec<PlayerId> {
    let mut lit: Vec<_> = app
        .world_mut()
        .query::<(&Lit, &Outline)>()
        .iter(app.world())
        .filter(|(_, rim)| rim.color.alpha() > 0.0)
        .map(|(plate, _)| plate.0)
        .collect();
    lit.sort_unstable();
    lit
}

fn number(app: &mut App, player: PlayerId) -> String {
    app.world_mut()
        .query::<(&RingNumber, &Text)>()
        .iter(app.world())
        .find(|(number, _)| number.0 == player)
        .map(|(_, text)| text.0.clone())
        .unwrap()
}

/// Which of `player`'s two marks are hidden: (at the board, on the chip).
fn hidden(app: &mut App, player: PlayerId) -> [bool; 2] {
    let mut hidden = [false; 2];
    for (mark, shown) in app
        .world_mut()
        .query::<(&RingMark, &Visibility)>()
        .iter(app.world())
    {
        if mark.player == player {
            hidden[usize::from(mark.chip)] = *shown == Visibility::Hidden;
        }
    }
    hidden
}

/// The middle and the width of the emblem in the air. Only its sparks have a
/// ground of their own: a light's would be a square.
fn flying(app: &mut App) -> (Vec2, f32) {
    let mut pieces = app.world_mut().query::<(&Piece, &BackgroundColor)>();
    for (piece, ground) in pieces.iter(app.world()) {
        let spark = matches!(piece, Piece::Spark(_));
        assert!(spark || ground.0.alpha() == 0.0, "{piece:?} is filled");
    }
    let (_, node, at) = app
        .world_mut()
        .query::<(&Growing, &ComputedNode, &UiGlobalTransform)>()
        .single(app.world())
        .unwrap();
    let scale = node.inverse_scale_factor;
    let wide = node.size().x * at.to_scale_angle_translation().0.x;
    (at.translation * scale, wide * scale)
}

fn at_the_board(app: &mut App, player: PlayerId) -> Vec2 {
    app.world_mut()
        .query::<(&RingMark, &ComputedNode, &UiGlobalTransform)>()
        .iter(app.world())
        .find(|(mark, ..)| mark.player == player && !mark.chip)
        .map(|(_, node, at)| at.translation * node.inverse_scale_factor)
        .unwrap()
}

/// The emblem rises out of the tempted seat's own mark at any count of
/// seats, both of its plates light their rims, the number waits for the
/// emblem, and when it is back everything is as a plate at rest.
#[test]
fn a_temptation_rises_out_of_the_seats_own_mark_and_comes_back() {
    for seats in 1..=8_u8 {
        let mut app = stage(seats, 250.0);
        let mut counts = vec![2; usize::from(seats)];
        table(&mut app, &counts);
        app.update();
        assert!(growing(&mut app).is_empty(), "joined, not tempted");
        let last = PlayerId::new(seats - 1);
        counts[usize::from(last.get())] = 3;
        table(&mut app, &counts);
        app.update();
        app.update();
        assert_eq!(growing(&mut app), [last]);
        assert_eq!(lit(&mut app), [last, last]);
        assert_eq!(hidden(&mut app, last), [true, false]);
        assert_eq!(number(&mut app, last), "2");
        let mark = at_the_board(&mut app, last);
        let (at, wide) = flying(&mut app);
        assert!(at.distance(mark) < 6.0, "{at} for {mark}");
        assert!((15.0..26.0).contains(&wide), "{wide}");

        forward(&mut app, 0.45);
        let (at, wide) = flying(&mut app);
        let [big, rise] = if last.get() == 0 { OWN } else { OTHER };
        assert!((wide - big).abs() < 1.0, "{wide} of {big}");
        assert!(at.distance(mark - Vec2::Y * rise) < 1.5, "{at} over {mark}");

        forward(&mut app, 0.2);
        assert_eq!(number(&mut app, last), "3");
        forward(&mut app, 0.3);
        assert!(growing(&mut app).is_empty());
        assert_eq!(hidden(&mut app, last), [false, false]);
        assert_eq!(lit(&mut app), [last, last], "the rim goes last");
        forward(&mut app, 0.6);
        assert!(lit(&mut app).is_empty());
        assert!(app.world().resource::<crate::Duel>().ring_signs.is_empty());
    }
}

/// A plate at the window's upper edge has no room above it: the emblem sinks
/// under it instead, and no edge cuts it.
#[test]
fn the_emblem_keeps_inside_the_window() {
    let mut app = stage(1, 20.0);
    table(&mut app, &[0]);
    app.update();
    table(&mut app, &[1]);
    app.update();
    app.update();
    let mark = at_the_board(&mut app, PlayerId::new(0));
    assert_eq!(number(&mut app, PlayerId::new(0)), "", "no level before");
    forward(&mut app, 0.45);
    assert!(flying(&mut app).0.y > mark.y + 40.0);
    let window = Vec2::new(844.0, 390.0);
    for mark in [Vec2::new(4.0, 200.0), Vec2::new(840.0, 380.0)] {
        let (to, big) = flight(mark, window, true);
        assert!((big - OTHER[0]).abs() < 1e-3, "a phone's");
        let at = mark + to;
        assert!(at.cmpge(Vec2::splat(EDGE)).all() && at.cmple(window - EDGE).all());
    }
}

/// Where nothing may move the rims stand and go, and the level is said at
/// once.
#[test]
fn a_still_table_lights_the_rim_and_nothing_else() {
    let mut app = stage(2, 250.0);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    let other = PlayerId::new(1);
    table(&mut app, &[0, 2]);
    table(&mut app, &[0, 3]);
    app.update();
    app.update();
    assert!(growing(&mut app).is_empty());
    assert_eq!(hidden(&mut app, other), [false, false]);
    assert_eq!(
        (lit(&mut app), number(&mut app, other)),
        (vec![other; 2], "3".into())
    );
    forward(&mut app, ringsign::TINTED);
    assert!(lit(&mut app).is_empty());
}

/// The table is not told of the sign's clock, or every reader of the duel
/// would run on each of its frames.
#[test]
fn the_moment_changes_nothing_for_the_rest_of_the_table() {
    #[derive(Resource, Default)]
    struct Changes(u32);
    let mut app = stage(2, 250.0);
    table(&mut app, &[1, 1]);
    table(&mut app, &[2, 1]);
    app.init_resource::<Changes>().add_systems(
        PostUpdate,
        |duel: Res<crate::Duel>, mut seen: ResMut<Changes>| {
            seen.0 += u32::from(duel.is_changed());
        },
    );
    app.update();
    let after = app.world().resource::<Changes>().0;
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(growing(&mut app).len(), 1);
    assert_eq!(app.world().resource::<Changes>().0, after);
}

/// Every stage's emblem is as wide as it was asked to be, however far its
/// light reaches, and the row of four fits a sheet at every scale.
#[test]
fn an_emblem_takes_its_own_width_and_no_more() {
    let (mut app, _) = crate::face::testing::layout_app();
    let mut commands = app.world_mut().commands();
    for (width, scale) in [(230.0, 1.0), (330.0, 1.3), (792.0, 1.5)] {
        let sheet = commands
            .spawn(Node {
                width: px(width),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        let row = row(&mut commands, 3, scale);
        commands.entity(sheet).add_child(row);
    }
    app.world_mut().flush();
    app.update();
    app.update();
    let mut emblems = app
        .world_mut()
        .query::<(&Emblem, &ComputedNode, &ChildOf)>();
    let mut shown = Vec::new();
    for (emblem, node, inlay) in emblems.iter(app.world()) {
        let size = node.size();
        assert!((size.x - size.y).abs() < 1.1 && size.x >= 27.0, "{size}");
        let inlay = app.world().get::<ComputedNode>(inlay.parent()).unwrap();
        assert!(inlay.size().x >= 4.0 * size.x);
        shown.push(emblem.0);
    }
    shown.sort_unstable();
    assert_eq!(shown, [0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3]);
}
