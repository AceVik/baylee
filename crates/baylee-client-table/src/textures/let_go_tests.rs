//! What the cache keeps when the system is short of memory, and what is
//! fetched ahead afterwards.

use super::*;
use crate::memory::LetGo;
use baylee_core::ids::{PlayerId, PrintRef};

const PICTURES: u16 = 8;

fn key(print: u16) -> ImageKey {
    ImageKey::new(PrintRef::new(print), 0, ArtSize::Small)
}

/// A full cache of which a quarter, two pictures, may stay. All have
/// arrived, the first is the oldest, and nobody else holds one.
fn full() -> App {
    let mut images = Assets::<Image>::default();
    let room = usize::from(PICTURES) * ArtSize::Small.decoded_bytes();
    let mut textures = CardTextures::new(&mut images, room);
    for print in 0..PICTURES {
        textures.handles.insert(key(print), images.reserve_handle());
        assert!(textures.budget.insert(key(print)).is_empty());
        textures.mark_arrived(key(print));
    }
    let mut app = App::new();
    app.insert_resource(textures)
        .add_message::<LetGo>()
        .add_systems(Update, let_go);
    app.update();
    assert_eq!(kept(&app).len(), usize::from(PICTURES), "nothing was asked");
    app
}

fn textures(app: &mut App) -> Mut<'_, CardTextures> {
    app.world_mut().resource_mut::<CardTextures>()
}

fn kept(app: &App) -> Vec<ImageKey> {
    let textures = app.world().resource::<CardTextures>();
    let mut kept: Vec<_> = textures.handles.keys().copied().collect();
    kept.sort_unstable();
    kept
}

fn ask(app: &mut App) {
    app.world_mut().write_message(LetGo);
    app.update();
}

#[test]
fn a_picture_a_node_shows_outlives_younger_ones_nobody_does() {
    let mut app = full();
    let node = textures(&mut app).handles[&key(0)].clone();
    ask(&mut app);
    assert_eq!(kept(&app), [key(0), key(7)]);
    drop(node);
}

/// Nothing holds the picture of a card on the table before it has arrived,
/// and nothing would ask for it again.
#[test]
fn a_picture_on_its_way_is_not_dropped() {
    let mut app = full();
    textures(&mut app).arrived.remove(&key(0));
    ask(&mut app);
    assert_eq!(kept(&app), [key(0), key(7)]);
}

/// `cardmat::let_go` and `table::let_go` ran just before, and what they
/// dropped holds its picture until the frame is over.
#[test]
fn what_a_surface_shows_outlives_what_a_dropped_material_still_holds() {
    for surface in [Surface::Table, Surface::Sheet] {
        let mut app = full();
        let materials: Vec<_> = textures(&mut app).handles.values().cloned().collect();
        textures(&mut app).touch_visible(surface, &[key(0)]);
        let young: Vec<_> = (1..PICTURES).map(key).collect();
        textures(&mut app).budget.touch_all(young);
        ask(&mut app);
        assert_eq!(kept(&app), [key(0), key(7)], "{surface:?}");
        drop(materials);
    }
}

/// The retry goes by the handle: a failure kept without one stood for the
/// rest of the game.
#[test]
fn a_failure_goes_with_its_picture_and_is_drawn_anew() {
    let mut app = full();
    let mut cache = textures(&mut app);
    cache.arrived.remove(&key(0));
    cache.mark_failed(key(0), Failure::Load(1));
    let before = cache.epoch();
    ask(&mut app);
    assert_eq!(kept(&app), [key(6), key(7)]);
    let cache = textures(&mut app);
    assert!(!cache.has_failed(key(0)));
    assert_ne!(cache.epoch(), before);
    assert!(cache.due_for_retry().is_empty());
}

/// The print table is fetched ahead, rests while memory is short, and is
/// fetched to its end after that.
#[test]
fn fetching_ahead_rests_and_begins_again() {
    const PRINTS: u16 = 40;
    let mut app = App::new();
    app.add_plugins((bevy::app::TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<Image>()
        .init_resource::<Time>()
        .init_resource::<Preload>()
        .add_message::<LetGo>()
        .add_systems(Update, (let_go, drive_preloads).chain());
    let cache = CardTextures::new(
        &mut app.world_mut().resource_mut::<Assets<Image>>(),
        default_budget_bytes(),
    );
    let statics = GameStatic {
        view_version: baylee_view::VIEW_VERSION,
        game_id: String::new(),
        your_seat: PlayerId::new(0),
        seats: Vec::new(),
        prints: (0..PRINTS)
            .map(|print| {
                Some(baylee_view::PrintEntry {
                    scryfall_id: format!("11111111-2222-3333-4444-{print:012}"),
                    lang: "en".into(),
                    finish: baylee_view::Finish::Normal,
                })
            })
            .collect(),
        decision_secs: None,
        reconnect_secs: None,
        table_seed: 0,
    };
    let duel = crate::Duel {
        statics: Some(statics),
        view: Some(baylee_client_core::test_support::ViewBuilder::new(2).build()),
        ..crate::Duel::default()
    };
    app.insert_resource(cache).insert_resource(duel);

    app.update();
    let first = textures(&mut app).issued();
    assert!((1..usize::from(PRINTS)).contains(&first), "{first}");
    ask(&mut app);
    // No network: what was asked for fails, which makes room for more.
    let frames = |app: &mut App, count: usize, seconds: f32| {
        for _ in 0..count {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs_f32(seconds));
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        textures(app).issued()
    };
    assert_eq!(frames(&mut app, 25, 1.0), first, "memory is short");
    app.world_mut().write_message(LetGo);
    assert_eq!(frames(&mut app, 25, 1.0), first, "and still is");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while frames(&mut app, 1, 1.0) < usize::from(PRINTS) {
        assert!(std::time::Instant::now() < until, "it never began again");
    }
    assert_eq!(frames(&mut app, 5, 1.0), usize::from(PRINTS), "each once");
}
