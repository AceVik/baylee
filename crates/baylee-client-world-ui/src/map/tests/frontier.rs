use super::*;
use crate::tests::layout::{bounds, layout, one_line_where};
use baylee_world_client_core::AtlasTrip;
use baylee_world_protocol::{RegionMap, Snapshot};

pub(super) fn capital() -> Box<Snapshot> {
    let mut city = snapshot();
    city.me.zone = Zone::Capital;
    city.actors[0].id = city.me.id;
    city.routes = RegionMap::starter().with_levels([
        (Zone::Forest, 1),
        (Zone::Forest, 10),
        (Zone::Meadow, 1),
        (Zone::Meadow, 3),
        (Zone::Fen, 4),
        (Zone::Fen, 6),
        (Zone::Ridge, 7),
        (Zone::Ridge, 10),
        (Zone::Frost, 11),
        (Zone::Frost, 15),
        (Zone::Gorge, 16),
        (Zone::Gorge, 20),
        (Zone::Bloom, 21),
        (Zone::Bloom, 25),
        (Zone::Summit, 26),
        (Zone::Summit, 30),
        (Zone::Dungeon, 8),
        (Zone::Dungeon, 50),
    ]);
    // Deliberately not the order on the atlas.
    city.exits = vec![
        gate(Zone::Harbor, 210),
        gate(Zone::Ridge, -210),
        Exit {
            at: Point { x: -210, z: 10 },
            edge: Point { x: -235, z: 10 },
            to: Zone::Meadow,
        },
        Exit {
            at: Point { x: 210, z: 0 },
            edge: Point { x: 235, z: 0 },
            to: Zone::Summit,
        },
    ];
    city.exit = city.exits[0].at;
    assert!(city.valid());
    city
}

#[test]
fn all_districts_fit_and_only_local_exits_request_a_walk() {
    for size in [UVec2::new(1280, 720), UVec2::new(1920, 1080)] {
        let mut game = layout(size);
        show(&mut game, Event::View(capital()));
        press(&mut game, "map", 0);
        game.update();
        for label in [
            "Sonnenhain",
            "Flüsterwald",
            "Echogewölbe",
            "Goldauen",
            "Schilfbruch",
            "Glutkamm",
            "Oberstadt",
            "Hafenviertel",
            "Sternhafen · Oberstadt",
            "Sicheres Gebiet",
            "Frosthain",
            "Sonnenklamm",
            "Mondblütenhain",
            "Sturmkrone",
            "1–3",
            "4–6",
            "7–10",
            "8–50",
            "11–15",
            "16–20",
            "21–25",
            "26–30",
        ] {
            // A gate's pin, its hidden tooltip, and the destination card
            // all use the same name. Measure the actual grid label.
            one_line_where(&mut game, label, |world, mut id| {
                while let Some(parent) = world.get::<ChildOf>(id) {
                    id = parent.parent();
                    if world
                        .get::<Node>(id)
                        .is_some_and(|node| node.display == Display::Grid)
                    {
                        return true;
                    }
                }
                false
            });
        }
        let [coast, mountains, fields, summit] = [0, 1, 2, 3].map(|i| {
            let id = control(&mut game, "atlas-trip", i).unwrap();
            let rect = bounds(game.world(), id);
            assert!(rect.width() >= 114. && rect.height() >= 54., "{rect:?}");
            assert!(rect.min.cmpge(Vec2::ZERO).all() && rect.max.cmple(size.as_vec2()).all());
            rect
        });
        assert!(mountains.max.y < fields.min.y && fields.max.y < coast.min.y);
        assert!(fields.max.x < mountains.min.x && fields.max.x < coast.min.x);
        assert!(mountains.max.x < summit.min.x && (summit.min.y - fields.min.y).abs() < 1.);
        assert!(control(&mut game, "atlas-trip", 4).is_none());
        assert_eq!(targets(&mut game), [Subject::Exit(2); 2]);
        press(&mut game, "atlas-trip", 2);
        let client = game.world().resource::<WorldClient>();
        assert_eq!(
            client.atlas_trip,
            Some(AtlasTrip::Exit(Zone::Capital, Zone::Meadow))
        );
        assert!(client.outbox.is_empty());
    }
}

#[test]
fn v3_keeps_the_small_scale_without_a_phantom_fourth_column() {
    let mut city = capital();
    city.routes = RegionMap::new(
        [
            (Zone::Town, Zone::Forest),
            (Zone::Forest, Zone::Dungeon),
            (Zone::Town, Zone::Meadow),
            (Zone::Forest, Zone::Fen),
            (Zone::Meadow, Zone::Fen),
            (Zone::Fen, Zone::Ridge),
            (Zone::Meadow, Zone::Capital),
            (Zone::Ridge, Zone::Capital),
            (Zone::Capital, Zone::Harbor),
        ]
        .into_iter()
        .flat_map(|(a, b)| [(a, b), (b, a)]),
    );
    city.exits.retain(|e| e.to != Zone::Summit);
    assert!(city.valid());
    assert_eq!(super::super::regions::columns(&city), 3);
    assert_eq!(city.routes.radius(Zone::Fen), Point::COMPACT);
    let mut game = layout(UVec2::new(1280, 720));
    show(&mut game, Event::View(city));
    press(&mut game, "map", 0);
    game.update();
    let id = control(&mut game, "atlas-trip", 0).unwrap();
    assert!(bounds(game.world(), id).width() > 137.);
    assert!(control(&mut game, "atlas-trip", 3).is_none());
}

#[test]
fn the_current_package_decides_the_way_and_the_visible_districts() {
    let mut game = app();
    let mut old = snapshot();
    old.routes = RegionMap::new([(Zone::Town, Zone::Forest), (Zone::Forest, Zone::Town)]);
    show(&mut game, Event::View(old));
    press(&mut game, "map", 0);
    let world = game.world_mut();
    assert!(!world.query::<&Text>().iter(world).any(|line| matches!(
        line.0.as_str(),
        "Goldauen" | "Amberfields" | "Echogewölbe" | "Echo Vault"
    )));
    let mut view = capital();
    // A custom pack moves the only link to Sonnenhain to the docks.
    view.routes = RegionMap::new([
        (Zone::Capital, Zone::Harbor),
        (Zone::Harbor, Zone::Capital),
        (Zone::Harbor, Zone::Town),
        (Zone::Town, Zone::Harbor),
    ]);
    view.exits.truncate(1);
    assert!(view.valid());
    assert_eq!(
        Goal::for_quest(&view, view.quest.as_ref().unwrap()),
        Goal::Travel(Zone::Harbor)
    );
}

#[test]
fn overlapping_names_yield_to_the_merchant_then_return_when_a_patrol_moves() {
    use crate::map::labels::Caption;
    let mut game = layout(UVec2::new(1280, 720));
    let mut city = capital();
    city.npcs[0].at = Point { x: 87, z: 0 };
    let mut local = city.npcs[0].clone();
    local.id = 19;
    local.name.de = "Stadtführerin Eline".into();
    local.offers.clear();
    local.role = NpcRole::Villager;
    local.at.z = 16;
    city.npcs.push(local);
    show(&mut game, Event::View(city));
    press(&mut game, "map", 0);
    game.update();
    let displayed = |game: &mut App, priority| {
        let world = game.world_mut();
        world
            .query::<(&Caption, &Visibility)>()
            .iter(world)
            .any(|(label, state)| label.priority == priority && *state == Visibility::Inherited)
    };
    assert!(displayed(&mut game, 2));
    assert!(!displayed(&mut game, 4));
    show(
        &mut game,
        Event::Motion {
            zone: Zone::Capital,
            actors: vec![],
            npcs: vec![NpcPosition {
                id: 19,
                at: Point { x: 87, z: 65 },
            }],
        },
    );
    game.update();
    assert!(displayed(&mut game, 4));
}

#[test]
fn harbour_piers_and_the_three_wilderness_surfaces_match_their_footprints() {
    let water = |left, right| Footprint::Rect {
        min: Point { x: left, z: 40 },
        max: Point { x: right, z: 160 },
    };
    let docks = ink::landscape(
        Zone::Harbor,
        240,
        &[water(-100, -20), water(20, 100)],
        &[],
        &[],
    );
    let fen = ink::landscape(Zone::Fen, 240, &[water(20, 100)], &[], &[]);
    let ridge = ink::landscape(Zone::Ridge, 240, &[water(20, 100)], &[], &[]);
    let fields = ink::landscape(Zone::Meadow, 240, &[water(20, 100)], &[], &[]);
    let warm = |pixels: &[u8], x: usize, z: usize| {
        let stride = ink::SIZE / ink::span(240) as usize;
        let start = 4 * (ink::SIZE * (ink::SIZE / 2 + z * stride) + ink::SIZE / 2 + x * stride);
        pixels[start] > pixels[start + 2]
    };
    assert!(warm(&docks, 0, 9));
    assert!(!warm(&docks, 4, 9));
    assert!(!warm(&fen, 4, 9));
    assert!(warm(&ridge, 4, 9));
    assert!(warm(&fields, 4, 9));
}
