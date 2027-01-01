//! The throws run through a table without a window: what is thrown, when it
//! lies, and when it is gone again.

use baylee_client_core::{
    dice::{Coins, Dice, PlanarFace, Throws, What},
    layout::TableLayout,
    prefs::{DicePrefs, DiceThrows},
    tableview::TableFrame,
    test_support::ViewBuilder,
};
use baylee_core::ids::PlayerId;
use baylee_dice::render::DiceMaterial;
use baylee_view::{GameStatic, SeatIdentity};
use bevy::prelude::*;

use super::{flight, kit, opening, show, show::Show};
use crate::{
    Duel,
    hud::{
        UiFonts,
        seatbar::attached::{self, Panel},
    },
    outside::Behind,
    prefs::Prefs,
    settings::ClientSettings,
    table::{CameraRig, Canvas, Lens, ShownRig},
};

/// A system that asks for one thing twice stops the client the first time it
/// runs.
#[test]
fn no_system_asks_for_the_same_thing_twice() {
    let mut world = World::new();
    IntoSystem::into_system(super::kit::lay_out).initialize(&mut world);
    IntoSystem::into_system(super::kit::bake).initialize(&mut world);
    IntoSystem::into_system(super::show::fetch).initialize(&mut world);
    IntoSystem::into_system(super::opening::first).initialize(&mut world);
    IntoSystem::into_system(super::show::start).initialize(&mut world);
    IntoSystem::into_system(super::show::make_way).initialize(&mut world);
    IntoSystem::into_system(super::show::roll).initialize(&mut world);
    IntoSystem::into_system(super::show::stand).initialize(&mut world);
    IntoSystem::into_system(super::flight::settle).initialize(&mut world);
}

const FULL_HD: Vec2 = Vec2::new(1920.0, 1080.0);
const LAPTOP: Vec2 = Vec2::new(1366.0, 768.0);
const PHONE: Vec2 = Vec2::new(844.0, 390.0);

fn p(seat: u8) -> PlayerId {
    PlayerId::new(seat)
}

/// A table of `seats` at the start of its game, seen as the client frames it.
fn table_of(seats: u8, window: Vec2, dice: DicePrefs, reduced: bool) -> App {
    arranged_table(seats, window, dice, reduced, None)
}

fn arranged_table(
    seats: u8,
    window: Vec2,
    dice: DicePrefs,
    reduced: bool,
    arrangement: Option<baylee_client_core::tableview::Arrangement>,
) -> App {
    let mut app = App::new();
    let players: Vec<PlayerId> = (0..seats).map(p).collect();
    let mut duel = Duel {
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
    if let Some(arrangement) = arrangement {
        duel.arrangement = arrangement;
    }
    let mut builder = ViewBuilder::new(seats);
    if arrangement.is_some() {
        let mut plane = baylee_client_core::test_support::printed(900, 0, "Grixis", 0);
        plane.types = baylee_core::types::TypeSet::PLANE;
        builder = builder.with_command(0, vec![plane]);
    }
    let mut view = builder.build();
    (view.turn, view.active) = (1, p(1));
    duel.hide_who_begins(&mut view, None, true);
    duel.view = Some(view);
    let (duel, rig) = laid(duel, window);
    let mut prefs = Prefs::default();
    prefs.edit().dice = dice;
    prefs.edit().reduce_motion = reduced;
    let mut held = Window::default();
    held.resolution.set(window.x, window.y);
    app.world_mut().spawn((held, bevy::window::PrimaryWindow));
    let lens = Lens::new(rig, window);
    for (panel, (at, tilt, scale)) in panels(&duel, &lens) {
        app.world_mut().spawn((
            panel,
            Node {
                left: px(at.x),
                top: px(at.y),
                ..default()
            },
            UiTransform {
                rotation: Rot2::radians(tilt),
                scale: Vec2::splat(scale),
                ..default()
            },
        ));
    }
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
        .insert_resource(ShownRig::standing(rig))
        .add_systems(Startup, kit::lay_out)
        .add_systems(
            Update,
            (
                show::fetch,
                opening::first,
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

/// Everybody's name plate and phase track, where the client stands them.
fn panels(duel: &Duel, lens: &Lens) -> Vec<(Panel, (Vec2, f32, f32))> {
    let players = duel.layout.iter().flat_map(TableLayout::on_felt);
    players
        .flat_map(|slot| [Panel::Identity, Panel::Phases].map(|panel| (slot.player, panel)))
        .filter_map(|(player, panel)| {
            Some((panel, attached::pose(duel, Some(lens), player, panel, 1.0)?))
        })
        .collect()
}

/// `duel` on its table as the client lays it out in `window`, and the rig the
/// camera settles on.
fn laid(mut duel: Duel, window: Vec2) -> (Duel, CameraRig) {
    let canvas = Canvas::for_table(window, duel.arrangement).with_hand(&duel);
    duel.canvas_aspect = Some(canvas.aspect());
    duel.canvas_frame = Some(TableFrame::of(window.x, window.y));
    crate::rebuild_board(&mut duel);
    let mut app = App::new();
    app.init_resource::<CameraRig>()
        .init_resource::<crate::table::CameraPose>()
        .insert_resource(duel)
        .add_systems(Update, crate::table::frame_table);
    let mut held = Window::default();
    held.resolution.set(window.x, window.y);
    app.world_mut().spawn(held);
    app.update();
    let duel = app.world_mut().remove_resource::<Duel>().expect("a duel");
    (duel, *app.world().resource::<CameraRig>())
}

/// How the table of `app` is seen.
fn seen(app: &App, window: Vec2) -> Lens {
    let rig = app.world().resource::<ShownRig>().rig();
    Lens::new(rig.expect("a rig"), window)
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
    duel.tell_who_begins();
    if let Some(view) = &mut duel.view {
        view.turn = 4;
    }
}

/// The game of `app` is begun by this player.
fn begun_by(app: &mut App, begins: u8) {
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.tell_who_begins();
    let mut view = duel.view.take().expect("a view");
    view.active = p(begins);
    duel.hide_who_begins(&mut view, None, true);
    duel.view = Some(view);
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
fn planar_landings_in_every_offered_arrangement() {
    use baylee_client_core::tableview::Arrangement;
    let mut count = 0;
    let mut missed = Vec::new();
    for window in [FULL_HD, Vec2::new(844., 390.), Vec2::new(3840., 2160.)] {
        for seats in 2..=8 {
            for arrangement in
                Arrangement::offered_at(usize::from(seats), TableFrame::of(window.x, window.y))
            {
                let mut app = arranged_table(seats, window, on(), true, Some(arrangement));
                under_way(&mut app);
                throw(&mut app, seats - 1, What::Planar(PlanarFace::Planeswalk));
                wait(&mut app, 0.3);
                let lens = seen(&app, window);
                let world = app.world();
                let duel = world.resource::<Duel>();
                let mut floor = super::spot::Floor::default();
                for slot in duel.layout.as_ref().unwrap().on_felt() {
                    let half = slot.half_extent
                        + Vec2::splat(baylee_client_core::tabletop::MAT_MARGIN * slot.scale);
                    let quad =
                        attached::drawn_quad(slot.center - half, half * 2., -slot.facing, 1.);
                    floor.mats.extend(lens.corners(quad));
                }
                let show = world.resource::<Show>();
                if !show
                    .casts()
                    .any(|(parts, _)| parts.iter().all(|rect| !floor.on_mat(*rect)))
                {
                    eprintln!(
                        "miss {seats} {arrangement:?} {:?} {:?}",
                        floor.mats,
                        show.casts().collect::<Vec<_>>()
                    );
                    missed.push((window, seats, arrangement));
                }
                count += 1;
            }
        }
    }
    eprintln!("{count} planar landings, {} obstructed", missed.len());
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn the_planar_die_names_its_roller_and_result() {
    let mut app = table_of(2, FULL_HD, on(), false);
    under_way(&mut app);
    throw(&mut app, 0, What::Planar(PlanarFace::Chaos));
    wait(&mut app, 2.0);
    assert_eq!(pieces(&mut app), 2);
    assert!(words(&mut app).contains(&"You".into()));
    assert!(words(&mut app).contains(&"Chaos".into()));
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

/// Where a die is seen, from what it covers of the window.
fn die(covers: Rect) -> Vec2 {
    covers.center() - Vec2::Y * super::spot::AIR * 0.5
}

/// Whether a ring round the dial fits between the name plates of `seats`. In
/// a small window with more than four they stand on it, and everybody rolls
/// on their own board.
fn ringed(seats: u8, window: Vec2) -> bool {
    seats <= 4 || window == FULL_HD
}

/// The first roll of `seats` in `window`, begun by `begins`: each player's
/// die and what is written under it. Checked for what holds at every table.
fn first_roll(seats: u8, window: Vec2, begins: u8, family: &str) -> Vec<[Rect; 2]> {
    let at = format!("{seats} seats at {window}, {begins} begins{family}");
    let mut app = table_of(seats, window, on(), false);
    begun_by(&mut app, begins);
    let mut duel = app.world_mut().resource_mut::<Duel>();
    for seat in &mut duel.statics.as_mut().expect("a table").seats {
        seat.display_name.push_str(family);
    }
    wait(&mut app, 1.0);
    let lens = seen(&app, window);
    let duel = app.world().resource::<Duel>();
    let layout = duel.layout.as_ref().expect("a table");
    let rim = super::ring::rim(duel);
    let casts: Vec<([Rect; 2], String)> = app.world().resource::<Show>().casts().collect();
    assert_eq!(casts.len(), usize::from(seats), "{at}");
    let mut out = Vec::new();
    for (parts, who) in &casts {
        let seat = who.split(' ').nth(1).map_or(0, |n| n.parse().unwrap());
        let on = lens.on_plane(die(parts[0]), crate::table::TABLE_Y);
        let on = on.map(|on| Vec2::new(on.x, -on.z)).expect("felt");
        let board = layout.slot(p(seat)).expect("a seat").footprint_center();
        let off = on.normalize().angle_to(board.normalize());
        let straight = off.abs() < 0.01 || !ringed(seats, window);
        assert!(straight, "{at}: {who} lies {off} off its line");
        out.push(on.length());
        // The die stands over its own words.
        let words = parts[1].inflate(0.5);
        assert!(words.min.x <= parts[0].center().x && parts[0].center().x <= words.max.x);
        for (panel, (corner, tilt, scale)) in panels(duel, &lens) {
            if !matches!(panel, Panel::Identity) {
                continue;
            }
            let plate = attached::drawn_quad(corner, panel.size(), tilt, scale);
            for part in parts {
                let part = attached::drawn_quad(part.min, part.size(), 0.0, 1.0);
                assert!(!attached::overlaps(&plate, &part), "{at}: {who} on a plate");
            }
        }
    }
    let least = out.iter().copied().fold(f32::INFINITY, f32::min);
    let most = out.iter().copied().fold(0.0, f32::max);
    if ringed(seats, window) {
        assert!(most - least < most * 0.01, "{at}: {out:?}");
        assert!(
            least > rim,
            "{at}: {least} from the middle, the dial reaches {rim}"
        );
    }
    // One size, the dice and the pills under them.
    let deep = |part: usize| casts.iter().map(move |(it, _)| it[part].height());
    for part in [0, 1] {
        let first = deep(part).next().expect("dice");
        assert!(deep(part).all(|it| (it - first).abs() < 0.01), "{at}");
    }
    let radius = (casts[0].0[0].height() - super::spot::AIR) / 2.07;
    assert!(radius > 16.0, "{at}: dice of {radius} pixels");
    casts.into_iter().map(|(parts, _)| parts).collect()
}

#[test]
fn everybody_s_die_stands_on_one_ring_round_the_dial() {
    for window in [FULL_HD, LAPTOP, PHONE] {
        for seats in 2..=8 {
            // A phone sees one board at a time of more than two.
            if window == PHONE && seats > 2 {
                continue;
            }
            for family in ["", " von der Hohenburg"] {
                let first = first_roll(seats, window, 0, family);
                for begins in 1..seats {
                    // Nothing about the ring says who will begin.
                    let other = first_roll(seats, window, begins, family);
                    if !ringed(seats, window) {
                        continue;
                    }
                    for (a, b) in first.iter().zip(&other) {
                        assert!((a[0].center() - b[0].center()).length() < 0.1);
                    }
                }
            }
        }
    }
}

#[test]
fn a_table_of_four_is_rolled_for_below_beside_and_above_the_dial() {
    let mut app = table_of(4, FULL_HD, on(), false);
    wait(&mut app, 1.0);
    let dial = seen(&app, FULL_HD).project(Vec2::ZERO).expect("the dial");
    let show = app.world().resource::<Show>();
    let ways: Vec<Vec2> = show
        .casts()
        .map(|(parts, _)| die(parts[0]) - dial)
        .collect();
    let [mine, left, far, right] = ways[..] else {
        panic!("{ways:?}");
    };
    assert!(mine.y > 100.0 && mine.x.abs() < 2.0, "{ways:?}");
    assert!(far.y < -100.0 && far.x.abs() < 2.0, "{ways:?}");
    assert!(left.x < -100.0 && left.y.abs() < 2.0, "{ways:?}");
    assert!(right.x > 100.0 && right.y.abs() < 2.0, "{ways:?}");
    assert!((left.x + right.x).abs() < 2.0, "{ways:?}");
}

#[test]
fn a_sheet_over_the_middle_sends_the_first_roll_beside_it() {
    let mut app = table_of(2, FULL_HD, on(), false);
    let sheet = Rect::new(450.0, 95.0, 1470.0, 800.0);
    app.world_mut().spawn((
        crate::hud::TrayPanel,
        ComputedNode {
            size: sheet.size(),
            inverse_scale_factor: 1.0,
            ..ComputedNode::DEFAULT
        },
        UiGlobalTransform::from_translation(sheet.center()),
        InheritedVisibility::VISIBLE,
    ));
    wait(&mut app, 1.0);
    let casts: Vec<Rect> = app.world().resource::<Show>().covered().collect();
    assert_eq!(casts.len(), 2);
    assert!(
        casts.iter().all(|it| it.intersect(sheet).is_empty()),
        "{casts:?}"
    );
}

#[test]
fn nobody_rolls_where_the_first_player_was_given_or_the_game_is_under_way() {
    use bevy::ecs::system::RunSystemOnce;
    let asks = |app: &mut App| {
        let ask = |duel: Res<Duel>, chance: opening::Chance| chance.rolls_for(&duel);
        app.world_mut().run_system_once(ask).expect("a question")
    };
    // Each asked before its first frame, as its first view comes.
    let fresh = |dice: DicePrefs| {
        let mut app = table_of(2, FULL_HD, dice, false);
        app.insert_resource(Show::default());
        app
    };
    assert!(asks(&mut fresh(on())));
    assert!(!asks(&mut fresh(DicePrefs {
        throws: DiceThrows::Off,
        ..on()
    })));
    let mut given = fresh(on());
    given.world_mut().resource_mut::<Duel>().starter_given = true;
    assert!(!asks(&mut given));
    let mut told = fresh(on());
    told.insert_resource(Behind {
        starter_given: true,
        ..Behind::default()
    });
    assert!(!asks(&mut told));

    let mut late = table_of(2, FULL_HD, on(), false);
    under_way(&mut late);
    wait(&mut late, 2.0);
    assert_eq!(pieces(&mut late), 0);
    assert!(!asks(&mut late), "once in a game");
}

/// What everything at the table reads says nobody while the dice are in the
/// air and until they have been read, whoever begins and however many sit
/// there, and the gold caption comes with the name.
#[test]
fn nothing_says_who_begins_before_the_dice_do() {
    for seats in [2, 3, 4, 6, 8] {
        for begins in 0..seats {
            let at = format!("{seats} seats, {begins} begins");
            let mut app = table_of(seats, FULL_HD, on(), false);
            begun_by(&mut app, begins);
            let (mut lain, mut frames) = (0, 0);
            loop {
                wait(&mut app, 1.0 / 60.0);
                frames += 1;
                let gold = words(&mut app).iter().any(|it| it.contains(" first"));
                let duel = app.world().resource::<Duel>();
                let active = duel.view.as_ref().expect("a view").active;
                assert!(!(gold && duel.opening.keeps()), "{at}");
                if !duel.opening.keeps() {
                    assert_eq!(active, p(begins), "{at}");
                    break;
                }
                assert_eq!(active, baylee_client_core::dice::opening::NOBODY, "{at}");
                let show = app.world().resource::<Show>();
                let lies = !show.nothing_lies() && !show.tumbling();
                lain = if lies { lain + 1 } else { 0 };
                assert!(frames < 20 * 60, "{at}: nobody was ever told");
            }
            assert!(lain > 20, "{at}: told {lain} frames after the dice lay");
            wait(&mut app, 0.1);
            let said = words(&mut app);
            assert!(
                said.iter().any(|it| it.contains(" first")),
                "{at}: {said:?}"
            );
        }
    }
}

#[test]
fn the_first_turn_waits_for_the_dice_and_hurries_them() {
    use crate::host::HostMessage;
    let told_after = |waits: bool| {
        let mut app = table_of(2, FULL_HD, on(), false);
        wait(&mut app, 1.0);
        let mut duel = app.world_mut().resource_mut::<Duel>();
        let view = |deciding: &[u8], turn: u32| {
            let mut view = ViewBuilder::new(2).build();
            (view.turn, view.active) = (turn, p(1));
            view.deciding = deciding.iter().copied().map(p).collect();
            HostMessage::View(Box::new(view), None)
        };
        if waits {
            let through = duel.keep_back(vec![
                HostMessage::Spectators(1),
                view(&[0, 1], 1),
                view(&[0], 1),
                view(&[], 1),
                HostMessage::Spectators(2),
            ]);
            assert_eq!(through.len(), 3);
            assert_eq!(duel.kept_back.len(), 2, "and everything behind it");
        } else {
            let through = duel.keep_back(vec![view(&[0, 1], 1), view(&[1], 1)]);
            assert_eq!((through.len(), duel.kept_back.len()), (2, 0));
        }
        let mut after = 0;
        while app.world().resource::<Duel>().opening.keeps() {
            wait(&mut app, 1.0 / 60.0);
            after += 1;
        }
        after
    };
    let (alone, waited_for) = (told_after(false), told_after(true));
    assert!(
        waited_for + 15 < alone,
        "{waited_for} frames against {alone}"
    );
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

/// The die of a wide ring may stand on the table's edge. Its name may not
/// hang over the sky behind it.
#[test]
fn a_name_past_the_edge_is_not_on_the_table() {
    let floor = super::spot::Floor {
        // Seen from in front: the far edge is the shorter one.
        table: Some([
            Vec2::new(100.0, 100.0),
            Vec2::new(900.0, 100.0),
            Vec2::new(1000.0, 500.0),
            Vec2::new(0.0, 500.0),
        ]),
        ..default()
    };
    let name = |x: f32, y: f32| Rect::from_center_size(Vec2::new(x, y), Vec2::new(80.0, 30.0));
    assert!(floor.on_table(name(500.0, 480.0)));
    assert!(
        !floor.on_table(name(500.0, 490.0)),
        "half over the near edge"
    );
    assert!(!floor.on_table(name(120.0, 130.0)), "past the slanted side");
    assert!(super::spot::Floor::default().on_table(name(0.0, 0.0)));
}
