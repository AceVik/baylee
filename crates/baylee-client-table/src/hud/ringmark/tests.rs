use super::*;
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

/// The marks and items of every seat, laid out in a row of their own.
fn stage(seats: u8) -> App {
    let (mut app, _) = crate::face::testing::layout_app();
    app.insert_resource(crate::Duel::default())
        .init_resource::<crate::prefs::Prefs>()
        .add_systems(Update, show_the_temptation);
    let mut commands = app.world_mut().commands();
    let row = commands
        .spawn(Node {
            column_gap: px(60),
            padding: UiRect::all(px(40)),
            ..default()
        })
        .id();
    for seat in 0..seats {
        let player = PlayerId::new(seat);
        let cell = commands.spawn((Node::default(), item(player))).id();
        let mark = outline(&mut commands, player, 12.0, 0.0);
        commands.entity(cell).add_child(mark);
        commands.entity(row).add_child(cell);
    }
    app.world_mut().flush();
    app.update();
    app.update();
    app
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

fn tinted(app: &mut App) -> Vec<PlayerId> {
    let mut lit: Vec<_> = app
        .world_mut()
        .query::<(&RingItem, &BackgroundColor)>()
        .iter(app.world())
        .filter(|(_, ground)| ground.0.alpha() > 0.0)
        .map(|(item, _)| item.0)
        .collect();
    lit.sort_unstable();
    lit
}

/// One ring grows out of the tempted seat's mark at any count of seats, and
/// the first view of a table shows none.
#[test]
fn a_temptation_grows_out_of_the_seats_own_mark() {
    for seats in 1..=8_u8 {
        let mut app = stage(seats);
        let mut counts = vec![2; usize::from(seats)];
        table(&mut app, &counts);
        app.update();
        assert!(growing(&mut app).is_empty(), "joined, not tempted");
        let last = seats - 1;
        counts[usize::from(last)] = 5;
        table(&mut app, &counts);
        app.update();
        assert_eq!(growing(&mut app), [PlayerId::new(last)]);
        assert!(tinted(&mut app).is_empty(), "the ring is the whole sign");
        let mark = app
            .world_mut()
            .query::<(&RingMark, &ComputedNode, &UiGlobalTransform)>()
            .iter(app.world())
            .find(|(mark, ..)| mark.player.get() == last)
            .map(|(_, node, at)| at.translation * node.inverse_scale_factor)
            .unwrap();
        let ring = app
            .world_mut()
            .query::<&Growing>()
            .single(app.world())
            .unwrap();
        assert!(ring.at.distance(mark) < 0.5, "{} for {mark}", ring.at);
    }
}

/// Where nothing may move the item is tinted instead, and loses the tint.
#[test]
fn a_still_table_tints_the_number() {
    let mut app = stage(2);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    table(&mut app, &[0, 0]);
    table(&mut app, &[0, 1]);
    app.update();
    assert!(growing(&mut app).is_empty());
    assert_eq!(tinted(&mut app), [PlayerId::new(1)]);
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .ring_signs
        .tick(ringsign::TINTED);
    app.update();
    assert!(tinted(&mut app).is_empty());
}
