use super::*;
use bevy::picking::hover::PickingInteraction;
use std::time::Duration;

#[test]
fn ten_names_in_two_seconds_keep_the_frame_on_the_curve() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<UiFonts>()
        .init_resource::<Book>()
        .init_resource::<Rest>()
        .init_resource::<super::super::super::Page>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_systems(Update, (inspect, rise).chain());
    let mut window = Window::default();
    window.resolution.set(1440., 900.);
    app.world_mut().spawn(window);
    let mut names = vec![];
    for i in 0_u8..10 {
        let mut p = Preview::person(format!("Mira{i}#1000"), false);
        p.social = true;
        let source = app
            .world_mut()
            .spawn((
                p,
                ComputedNode {
                    size: Vec2::new(120., 36.),
                    ..default()
                },
                UiGlobalTransform::from_translation(Vec2::new(160., 200. + 44. * f32::from(i))),
            ))
            .id();
        names.push(source);
    }
    let advance = |app: &mut App, millis| {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(millis));
        app.update();
    };
    app.world_mut()
        .entity_mut(names[0])
        .insert(PickingInteraction::Hovered);
    advance(&mut app, 1);
    advance(&mut app, 310);
    let mut cards = app
        .world_mut()
        .query::<(Entity, &Visiting, &Node, &UiTransform)>();
    assert!(cards.iter(app.world()).next().is_none());
    advance(&mut app, 20);
    advance(&mut app, 130);
    let (root, card, ..) = cards.single(app.world()).unwrap();
    let rim = card.frame.rim;
    let mut previous = card.target;
    for (i, &e) in names.iter().enumerate() {
        if i > 0 {
            app.world_mut()
                .entity_mut(names[i - 1])
                .insert(PickingInteraction::None);
        }
        app.world_mut()
            .entity_mut(e)
            .insert(PickingInteraction::Hovered);
        for tick in 1_u8..=20 {
            advance(&mut app, 10);
            let (id, card, node, transform) = cards.single(app.world()).unwrap();
            assert_eq!((id, card.frame.rim, card.source), (root, rim, e));
            assert!(app.world().get_entity(rim).is_ok());
            let (Val::Px(x), Val::Px(y), Val::Px(dx), Val::Px(dy)) = (
                node.left,
                node.top,
                transform.translation.x,
                transform.translation.y,
            ) else {
                panic!("unplaced card")
            };
            let t = (f32::from(tick) / 9.).min(1.);
            let point = previous.lerp(card.target, t * t * (3. - 2. * t));
            assert!(point.abs_diff_eq(Vec2::new(x + dx, y + dy), 0.01));
            assert_eq!(node.width, px(280.));
        }
        previous = cards.single(app.world()).unwrap().1.target;
    }
    app.world_mut()
        .entity_mut(names[9])
        .insert(PickingInteraction::None);
    advance(&mut app, 150);
    assert!(cards.single(app.world()).is_ok());
    advance(&mut app, 20);
    assert!(cards.iter(app.world()).next().is_none());
}
