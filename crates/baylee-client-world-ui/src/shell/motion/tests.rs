use super::*;
use crate::tests::{app, control, layout::layout, press, show, snapshot};
use baylee_world_protocol::{Event, NpcRole};
use std::time::Duration;

fn marked(game: &mut App, part: Piece) -> Option<Entity> {
    let w = game.world_mut();
    w.query::<(Entity, &Piece)>()
        .iter(w)
        .find_map(|(id, piece)| (*piece == part).then_some(id))
}

fn advance(game: &mut App, ms: u64) {
    game.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(ms));
    game.update();
}

#[test]
fn inspecting_a_crowd_does_not_replace_the_hud_or_its_controls() {
    let mut game = app();
    let mut view = snapshot();
    view.npcs[0].role = NpcRole::Enemy;
    game.init_resource::<EnemyHover>();
    show(&mut game, Event::View(view));
    let deck = control(&mut game, "deck-pick", 0).unwrap();
    let journal = control(&mut game, "journal", 0).unwrap();
    let base = game.world().entities().len();
    for _ in 0..8 {
        for target in [Some(18), None] {
            game.world_mut().resource_mut::<EnemyHover>().0 = target;
            game.update();
            assert_eq!(marked(&mut game, Piece::Enemy).is_some(), target.is_some());
            assert_eq!(control(&mut game, "deck-pick", 0), Some(deck));
            assert_eq!(control(&mut game, "journal", 0), Some(journal));
        }
        assert_eq!(game.world().entities().len(), base);
    }
}

#[test]
fn open_rebuild_and_reduced_motion_leave_no_residual_scale() {
    let mut game = app();
    show(&mut game, Event::View(snapshot()));
    press(&mut game, "journal", 0);
    let panel = marked(&mut game, Piece::Window).unwrap();
    assert!(game.world().get::<UiTransform>(panel).unwrap().scale.x < 1.);
    advance(&mut game, 250);
    let world = game.world_mut();
    world.resource_mut::<WorldClient>().revision += 1;
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(8));
    game.update();
    let next = marked(&mut game, Piece::Window).unwrap();
    assert_ne!(panel, next);
    assert_eq!(
        game.world().get::<UiTransform>(next).unwrap().scale,
        Vec2::ONE
    );
    let before = game
        .world()
        .entity(next)
        .get_ref::<UiTransform>()
        .unwrap()
        .last_changed();
    game.update();
    assert_eq!(
        game.world()
            .entity(next)
            .get_ref::<UiTransform>()
            .unwrap()
            .last_changed(),
        before
    );
    press(&mut game, "close", 0);
    game.insert_resource(ReduceMotion(true));
    press(&mut game, "inventory", 0);
    let still = marked(&mut game, Piece::Window).unwrap();
    assert_eq!(
        game.world().get::<UiTransform>(still).unwrap().scale,
        Vec2::ONE
    );
}

#[test]
fn closure_only_leaves_an_inert_glass_surface_and_reopen_cancels_it() {
    let mut game = layout(UVec2::new(1280, 720));
    show(&mut game, Event::View(snapshot()));
    press(&mut game, "journal", 0);
    game.update();
    let close = control(&mut game, "close", 0).unwrap();
    press(&mut game, "close", 0);
    assert!(game.world().get_entity(close).is_err());
    let only_glass = |game: &mut App| {
        let w = game.world_mut();
        let mut q =
            w.query_filtered::<(Entity, &Pickable, Option<&Children>), With<glass::Departure>>();
        for (_, pickable, children) in q.iter(w) {
            assert_eq!(*pickable, Pickable::IGNORE);
            assert!(children.is_none());
        }
        q.iter(w).count()
    };
    assert_eq!(only_glass(&mut game), 1);
    press(&mut game, "inventory", 0);
    assert_eq!(only_glass(&mut game), 0);
    game.update();
    press(&mut game, "close", 0);
    game.insert_resource(ReduceMotion(true));
    game.update();
    assert_eq!(only_glass(&mut game), 0);
}

#[test]
fn time_tracks_survive_reconstruction_and_sanitize_spikes() {
    let mut ramp = Track::default();
    let mut split = Track::default();
    let halfway = ramp.sample(Some(1u8), 0.16, 0.08, false);
    for _ in 0..5 {
        split.sample(Some(1u8), 0.16, 0.016, false);
    }
    assert!((halfway - split.t).abs() < 1e-6);
    assert_eq!(ramp.sample(Some(1), 0.16, f32::NAN, false), halfway);
    assert_eq!(ramp.sample(Some(2), 0.16, 0., false), 0.);
    assert_eq!(ramp.sample(Some(2), 0.16, 42., false), 1.);
    assert_eq!(ramp.sample(Some(3), 0.16, 0., true), 1.);
}
