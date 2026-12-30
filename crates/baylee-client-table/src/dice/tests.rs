//! The throws run through a table without a window: what is thrown, when it
//! lies, and when it is gone again.

use baylee_client_core::{
    dice::{Coins, Dice, PlanarFace, Throws, What},
    layout::TableLayout,
    prefs::{DicePrefs, DiceThrows},
    test_support::ViewBuilder,
};
use baylee_core::ids::PlayerId;
use baylee_dice::render::DiceMaterial;
use baylee_view::{GameStatic, SeatIdentity};
use bevy::prelude::*;

use super::{flight, kit, show, show::Show};
use crate::{
    Duel, hud::UiFonts, outside::Behind, prefs::Prefs, settings::ClientSettings, table::ShownRig,
};

/// A system that asks for one thing twice stops the client the first time it
/// runs.
#[test]
fn no_system_asks_for_the_same_thing_twice() {
    let mut world = World::new();
    IntoSystem::into_system(super::kit::lay_out).initialize(&mut world);
    IntoSystem::into_system(super::kit::bake).initialize(&mut world);
    IntoSystem::into_system(super::show::fetch).initialize(&mut world);
    IntoSystem::into_system(super::show::first).initialize(&mut world);
    IntoSystem::into_system(super::show::start).initialize(&mut world);
    IntoSystem::into_system(super::show::make_way).initialize(&mut world);
    IntoSystem::into_system(super::show::roll).initialize(&mut world);
    IntoSystem::into_system(super::show::stand).initialize(&mut world);
    IntoSystem::into_system(super::flight::settle).initialize(&mut world);
}

const FULL_HD: Vec2 = Vec2::new(1920.0, 1080.0);
const PHONE: Vec2 = Vec2::new(844.0, 390.0);

fn p(seat: u8) -> PlayerId {
    PlayerId::new(seat)
}

/// A table of `seats` at the start of its game, seen as the client frames it.
fn table_of(seats: u8, window: Vec2, dice: DicePrefs, reduced: bool) -> App {
    let mut app = App::new();
    let players: Vec<PlayerId> = (0..seats).map(p).collect();
    let canvas = crate::table::Canvas::hud(window);
    let mut duel = Duel {
        layout: Some(TableLayout::new(&players, canvas.aspect(), None)),
        statics: Some(GameStatic {
            view_version: baylee_view::VIEW_VERSION,
            game_id: "dice-on-the-table".into(),
            your_seat: p(0),
            seats: players
                .iter()
                .map(|player| SeatIdentity {
                    player: *player,
                    display_name: format!("Seat {}", player.get()),
                    is_ai: false,
                    away: false,
                    team: None,
                    guest: false,
                })
                .collect(),
            prints: Vec::new(),
            decision_secs: None,
            reconnect_secs: None,
            table_seed: 77,
        }),
        ..Duel::default()
    };
    let mut view = ViewBuilder::new(seats).build();
    (view.turn, view.active) = (1, p(1));
    duel.view = Some(view);
    let mut prefs = Prefs::default();
    prefs.edit().dice = dice;
    prefs.edit().reduce_motion = reduced;
    let mut held = Window::default();
    held.resolution.set(window.x, window.y);
    app.world_mut().spawn((held, bevy::window::PrimaryWindow));
    app.init_resource::<Assets<Image>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Font>>()
        .init_resource::<Assets<DiceMaterial>>()
        .init_resource::<Time>()
        .init_resource::<ClientSettings>()
        .init_resource::<UiFonts>()
        .init_resource::<Show>()
        .insert_resource(prefs)
        .insert_resource(duel)
        .insert_resource(ShownRig::standing(framed(seats, window)))
        .add_systems(Startup, kit::lay_out)
        .add_systems(
            Update,
            (
                show::fetch,
                show::first,
                show::start,
                show::make_way,
                show::roll,
                show::stand,
                flight::settle,
            )
                .chain(),
        );
    app.update();
    app.world_mut().resource_mut::<kit::Kit>().call_it_baked();
    app
}

/// The rig the camera settles on for this table.
fn framed(seats: u8, window: Vec2) -> crate::table::CameraRig {
    let mut app = App::new();
    app.init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::table::CameraPose>()
        .add_systems(Update, crate::table::frame_table);
    let players: Vec<PlayerId> = (0..seats).map(p).collect();
    let canvas = crate::table::Canvas::hud(window);
    app.insert_resource(Duel {
        layout: Some(TableLayout::new(&players, canvas.aspect(), None)),
        ..Duel::default()
    });
    let mut held = Window::default();
    held.resolution.set(window.x, window.y);
    app.world_mut().spawn(held);
    app.update();
    *app.world().resource::<crate::table::CameraRig>()
}

fn wait(app: &mut App, seconds: f32) {
    for _ in 0..(seconds * 60.0).ceil() as usize {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        app.update();
    }
}

fn throw(app: &mut App, player: u8, what: What) {
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.throws.throw(p(player), what);
}

/// The game began long ago: nobody rolls for the first turn.
fn under_way(app: &mut App) {
    let mut duel = app.world_mut().resource_mut::<Duel>();
    if let Some(view) = &mut duel.view {
        view.turn = 4;
    }
}

fn pieces(app: &mut App) -> usize {
    let mut pieces = app.world_mut().query::<&flight::Piece>();
    pieces.iter(app.world()).count()
}

fn words(app: &mut App) -> Vec<String> {
    let mut words = app.world_mut().query::<&Text>();
    words.iter(app.world()).map(|text| text.0.clone()).collect()
}

fn on() -> DicePrefs {
    DicePrefs::default()
}

#[test]
fn a_throw_comes_lies_says_what_it_is_and_goes() {
    for (what, dice, said) in [
        (What::Dice(Dice::new(20, 17, 1)), 1, "17"),
        (What::Dice(Dice::new(100, 58, 1)), 2, "58"),
        (What::Dice(Dice::new(6, 4, 5)), 5, "= 20"),
        (What::Coins(Coins::new(true, 1)), 1, "won"),
        (What::Coins(Coins::new(false, 3)), 3, "0 of 3 won"),
        (What::Dice(Dice::new(7, 5, 1)), 1, "5"),
    ] {
        let mut app = table_of(2, FULL_HD, on(), false);
        under_way(&mut app);
        throw(&mut app, 1, what.clone());
        wait(&mut app, 0.2);
        // Each with its shadow.
        assert_eq!(pieces(&mut app), dice * 2, "{what:?}");
        let while_rolling = words(&mut app);
        assert_eq!(while_rolling, ["Seat 1"], "{what:?}: nobody knows it yet");
        wait(&mut app, 1.9);
        assert!(words(&mut app).iter().any(|word| word == said), "{what:?}");
        wait(&mut app, 2.4);
        assert_eq!((pieces(&mut app), words(&mut app).len()), (0, 0));
    }
}

/// The shadow is drawn after the dice and only the depth keeps it under them.
#[test]
fn whatever_is_thrown_lies_on_its_shadow_and_not_in_it() {
    let coin = What::Coins(Coins {
        count: 1,
        wins: 0,
        won: vec![false],
    });
    for what in [
        coin,
        What::Dice(Dice::new(20, 20, 1)),
        What::Dice(Dice::new(4, 2, 1)),
    ] {
        let mut app = table_of(2, FULL_HD, on(), false);
        under_way(&mut app);
        throw(&mut app, 0, what.clone());
        wait(&mut app, 2.2);
        let world = app.world_mut();
        let mut stand = world.query::<(&flight::Piece, &Transform, &Mesh3d)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let (mut lowest, mut highest, mut ground) = (f32::MAX, f32::MIN, 0.0);
        for (piece, transform, mesh) in stand.iter(world) {
            if piece.shadow {
                ground = transform.translation.y;
                continue;
            }
            let mesh = meshes.get(&mesh.0).expect("a mesh");
            let places = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|places| places.as_float3())
                .expect("places");
            for place in places {
                let y = transform.transform_point(Vec3::from_array(*place)).y;
                (lowest, highest) = (lowest.min(y), highest.max(y));
            }
        }
        assert!(
            (lowest - ground).abs() < 0.01,
            "{what:?}: {lowest} on {ground}"
        );
        assert!(highest > ground + 0.05, "{what:?}: {highest} over {ground}");
    }
}

#[test]
fn the_planar_die_is_thrown_from_outside_the_log() {
    let mut app = table_of(2, FULL_HD, on(), false);
    under_way(&mut app);
    throw(&mut app, 0, What::Planar(PlanarFace::Chaos));
    wait(&mut app, 2.0);
    assert_eq!((pieces(&mut app), words(&mut app)), (2, vec!["You".into()]));
}

#[test]
fn a_player_who_wants_no_throws_gets_none() {
    let off = DicePrefs {
        throws: DiceThrows::Off,
        ..on()
    };
    let mut app = table_of(4, FULL_HD, off, false);
    wait(&mut app, 1.5);
    throw(&mut app, 1, What::Dice(Dice::new(6, 2, 2)));
    wait(&mut app, 0.5);
    assert_eq!(pieces(&mut app), 0);
    assert!(!app.world().resource::<Duel>().throws.waits());
}

#[test]
fn where_motion_is_reduced_the_dice_lie_at_once() {
    let mut app = table_of(2, FULL_HD, on(), true);
    under_way(&mut app);
    throw(&mut app, 0, What::Dice(Dice::new(20, 9, 1)));
    wait(&mut app, 0.2);
    assert!(words(&mut app).contains(&"9".to_owned()));
}

#[test]
fn short_throws_are_shorter() {
    let short = DicePrefs {
        throws: DiceThrows::Short,
        ..on()
    };
    let lasts = |prefs| {
        let mut app = table_of(2, FULL_HD, prefs, false);
        under_way(&mut app);
        throw(&mut app, 0, What::Dice(Dice::new(20, 9, 1)));
        wait(&mut app, 0.05);
        let mut frames = 0;
        while pieces(&mut app) > 0 && frames < 600 {
            wait(&mut app, 1.0 / 60.0);
            frames += 1;
        }
        frames
    };
    let (long, short) = (lasts(on()), lasts(short));
    assert!(short * 2 < long + 20, "{short} frames against {long}");
}

#[test]
fn everybody_rolls_for_the_first_turn_once() {
    for (seats, window) in [(2, FULL_HD), (4, FULL_HD), (4, PHONE), (6, FULL_HD)] {
        let mut app = table_of(seats, window, on(), false);
        wait(&mut app, 1.0);
        assert_eq!(pieces(&mut app), usize::from(seats) * 2, "{seats} seats");
        let covers: Vec<Rect> = {
            let show = app.world().resource::<Show>();
            show.covered().collect()
        };
        for (k, a) in covers.iter().enumerate() {
            for b in &covers[k + 1..] {
                let both = a.intersect(*b);
                assert!(both.is_empty(), "{seats} seats at {window}: {a:?} {b:?}");
            }
        }
        let mut said = Vec::new();
        // Long enough for the two rolls again a tie may take.
        for _ in 0..22 {
            wait(&mut app, 0.5);
            said.extend(words(&mut app));
        }
        assert!(said.contains(&"Seat 1 goes first".to_owned()), "{said:?}");
        assert_eq!(pieces(&mut app), 0);
        wait(&mut app, 3.0);
        assert_eq!(pieces(&mut app), 0, "it is not rolled again");
    }
}

#[test]
fn nobody_rolls_where_the_first_player_was_given_or_the_game_is_under_way() {
    let mut given = table_of(2, FULL_HD, on(), false);
    given.world_mut().resource_mut::<Duel>().starter_given = true;
    let mut told = table_of(2, FULL_HD, on(), false);
    told.insert_resource(Behind {
        starter_given: true,
        ..Behind::default()
    });
    let mut late = table_of(2, FULL_HD, on(), false);
    under_way(&mut late);
    for mut app in [given, told, late] {
        wait(&mut app, 2.0);
        assert_eq!(pieces(&mut app), 0);
    }
}

#[test]
fn nothing_is_thrown_behind_the_cover_the_players_come_in_on() {
    use crate::{DuelPhase, journey::*};
    use bevy::ecs::system::RunSystemOnce;
    let mut app = table_of(2, FULL_HD, on(), false);
    let world = app.world_mut();
    let mut open = |phase: DuelPhase, destination: Destination| {
        world.insert_resource(State::new(phase));
        world.insert_resource(Journey {
            destination,
            ..Journey::default()
        });
        world.run_system_once(show::on).expect("a condition")
    };
    assert!(open(DuelPhase::Playing, Destination::Hidden));
    assert!(!open(DuelPhase::Playing, Destination::Table));
    assert!(!open(DuelPhase::Opening, Destination::Hidden));
}

#[test]
fn a_jump_in_a_replay_takes_the_dice_with_it() {
    let mut app = table_of(2, FULL_HD, on(), false);
    under_way(&mut app);
    throw(&mut app, 0, What::Dice(Dice::new(20, 9, 1)));
    wait(&mut app, 0.4);
    assert_eq!(pieces(&mut app), 2);
    app.world_mut().resource_mut::<Duel>().throws = Throws::default();
    wait(&mut app, 0.05);
    assert_eq!(pieces(&mut app), 0);
}

#[test]
fn a_card_that_comes_to_lie_under_them_sends_the_dice_off() {
    let gone_after = |card: bool| {
        let mut app = table_of(2, FULL_HD, on(), false);
        under_way(&mut app);
        throw(&mut app, 0, What::Dice(Dice::new(20, 9, 1)));
        wait(&mut app, 2.1);
        assert!(words(&mut app).contains(&"9".to_owned()));
        if card {
            let mut die = app.world_mut().query::<(&flight::Piece, &Transform)>();
            let (_, under) = die.iter(app.world()).next().expect("a die");
            let rest = crate::table::CardRest(Transform::from_translation(under.translation));
            app.world_mut().spawn((rest, InheritedVisibility::VISIBLE));
        }
        let mut after = 0.0;
        while pieces(&mut app) > 0 && after < 5.0 {
            wait(&mut app, 0.1);
            after += 0.1;
        }
        after
    };
    let (alone, card) = (gone_after(false), gone_after(true));
    assert!(card + 0.8 < alone, "{card} s with a card, {alone} s alone");
}

#[test]
fn the_next_throw_does_not_wait_for_the_last_one_to_have_been_admired() {
    let mut app = table_of(2, FULL_HD, on(), false);
    under_way(&mut app);
    throw(&mut app, 0, What::Dice(Dice::new(20, 9, 1)));
    throw(&mut app, 1, What::Dice(Dice::new(20, 3, 1)));
    let mut second = 0.0;
    while !words(&mut app).contains(&"3".to_owned()) && second < 10.0 {
        wait(&mut app, 0.1);
        second += 0.1;
    }
    assert!(second < 4.6, "the second one lay after {second} s");
}
