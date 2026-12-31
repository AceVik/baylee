use super::{Duel, Lang, Panel, PlayerId, SeatPlate, beside, face, hovered_team_seat};
use baylee_client_core::test_support::ViewBuilder;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
use std::time::Duration;

#[test]
fn at_each_edge_the_entire_card_clears_the_seat_hand_and_question() {
    for size in [
        Vec2::new(1366., 768.),
        Vec2::new(1440., 900.),
        Vec2::new(1920., 1080.),
    ] {
        let safe = Rect::from_corners(Vec2::ZERO, size - Vec2::Y * crate::hud::HAND_ZONE_H);
        let question = Rect::from_center_size(safe.center(), Vec2::new(372., 260.));
        let content = Vec2::new(face::WIDTH, face::HEIGHT);
        for at in [
            Vec2::new(75., safe.center().y),
            Vec2::new(size.x - 75., safe.center().y),
            Vec2::new(size.x / 2., 30.),
            Vec2::new(size.x / 2., size.y - 30.),
        ] {
            let seat = Rect::from_center_size(at, Vec2::new(150., 60.));
            let (center, k) = beside(seat, content, safe, Some(question)).unwrap();
            let card = Rect::from_center_size(center, content * k);
            assert!(card.width() <= size.x / 3. + 0.01);
            assert!(safe.contains(card.min) && safe.contains(card.max));
            assert!(card.intersect(seat).is_empty() && card.intersect(question).is_empty());
        }
    }
}

#[test]
fn crossing_the_gap_does_not_finish_a_short_hover_or_lose_an_open_card() {
    let (mut app, source) = hovered_team_seat();
    let mut cards = app.world_mut().query_filtered::<Entity, With<Panel>>();
    let advance = |app: &mut App, millis| {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(millis));
        app.update();
    };
    advance(&mut app, 0);
    app.world_mut()
        .entity_mut(source)
        .insert(PickingInteraction::None);
    advance(&mut app, 100);
    assert!(cards.iter(app.world()).next().is_none());
    app.world_mut()
        .entity_mut(source)
        .insert(PickingInteraction::Hovered);
    advance(&mut app, 1);
    advance(&mut app, 440);
    let id = cards.single(app.world()).unwrap();
    app.world_mut()
        .entity_mut(source)
        .insert(PickingInteraction::None);
    advance(&mut app, 70);
    app.world_mut()
        .entity_mut(id)
        .insert(PickingInteraction::Hovered);
    advance(&mut app, 150);
    advance(&mut app, 800);
    assert_eq!(cards.single(app.world()).unwrap(), id);
    app.world_mut()
        .entity_mut(id)
        .insert(PickingInteraction::None);
    advance(&mut app, 20);
    advance(&mut app, 250);
    assert!(cards.iter(app.world()).next().is_none());
}

#[test]
fn a_new_life_total_reuses_the_number_and_the_paper() {
    let (mut app, _) = hovered_team_seat();
    app.update();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(460));
    app.update();
    let mut labels = app.world_mut().query::<(Entity, &Text)>();
    let original = labels.iter(app.world()).map(|(e, _)| e).collect::<Vec<_>>();
    app.world_mut()
        .resource_mut::<Duel>()
        .view
        .as_mut()
        .unwrap()
        .seats[0]
        .life = 73;
    app.update();
    let life = labels
        .iter(app.world())
        .find(|(_, t)| t.0 == "73")
        .unwrap()
        .0;
    assert!(original.contains(&life));
}

#[test]
fn the_foot_does_not_read_a_private_role_hand_or_hidden_team() {
    use baylee_core::preset::Role;
    let view = ViewBuilder::new(5)
        .with_hidden_role(Role::Traitor)
        .with_hand(vec![("Private", 1, 1)])
        .build();
    let mut duel = Duel {
        view: Some(view),
        ..default()
    };
    let player = PlayerId::new(2);
    let lines = |duel: &Duel| {
        let plate = SeatPlate::of(duel.view.as_ref().unwrap(), player).unwrap();
        super::foot::Lines::read(duel, &plate, None, Lang::En, false, false)
    };
    let before = lines(&duel);
    let view = duel.view.as_mut().unwrap();
    view.my_role = Some(Role::Peasant);
    view.hand[0].name = "Different".into();
    assert!(lines(&duel) == before);
    let table = duel.view.as_mut().unwrap().table.as_mut().unwrap();
    table.roles = None;
    table.division = Some(default());
    let mut statics = baylee_client_core::test_support::statics(0);
    statics.seats[0].player = player;
    statics.seats[0].team = Some(8);
    duel.statics = Some(statics);
    assert!(lines(&duel) == before);
    duel.view
        .as_mut()
        .unwrap()
        .table
        .as_mut()
        .unwrap()
        .division
        .as_mut()
        .unwrap()
        .revealed[2] = Some(8);
    assert!(lines(&duel) != before);
}
