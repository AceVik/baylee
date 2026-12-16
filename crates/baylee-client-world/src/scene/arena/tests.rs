use super::*;
use crate::tests::{guest, snapshot};
use baylee_world_protocol::Zone;

#[test]
fn reinforcement_ranks_stay_at_contact_and_face_each_other() {
    let mut view = snapshot(Zone::Forest);
    view.obstacles.clear();
    let players = [-14, -5, 5, 14].map(|x| guest(Point { x, z: 137 }));
    let ids = players.iter().map(|actor| actor.id).collect();
    view.actors.extend(players);
    let anchor = view.npcs.iter().find(|npc| npc.id == 7).unwrap().at;
    let mut field = layout(
        &view,
        &Arena {
            players: ids,
            enemy: Some(7),
            reinforcements: vec![8, 9, 19],
        },
    )
    .unwrap();
    assert_eq!(field.actors.len(), 8);
    let hit = Ray3d::new(field.shape.centre + Vec3::Y * 7., Dir3::NEG_Y);
    assert!(field.shape.hit(hit).is_some());
    let outside = Ray3d::new(
        hit.origin + Vec3::X * (field.shape.radius + 0.1),
        Dir3::NEG_Y,
    );
    assert_eq!(field.shape.hit(outside), None);
    let enemies = field.actors.split_off(4);
    for (index, (_, participant)) in enemies.iter().enumerate() {
        assert!(participant.at.distance(ground(anchor)) < 2.4);
        assert!(participant.face.unwrap().z > participant.at.z);
        assert!(
            enemies[..index]
                .iter()
                .all(|(_, other)| (participant.at.x - other.at.x).abs() > 0.8)
        );
    }
    for (_, participant) in field.actors {
        assert!(participant.face.unwrap().z < participant.at.z);
    }
}

#[test]
fn refresh_keeps_the_ward_entity_and_retiring_the_fight_despawns_it() {
    let mut app = App::new();
    let mut view = snapshot(Zone::Town);
    let actor = guest(Point { x: 0, z: 60 });
    let id = actor.id;
    view.actors.push(actor);
    view.arenas.push(Arena {
        players: vec![id],
        enemy: None,
        reinforcements: vec![],
    });
    let root = app.world_mut().spawn_empty().id();
    app.insert_resource(Stage {
        root: Some(root),
        view: View::Explore(Zone::Town, view.exit),
        ..default()
    })
    .insert_resource(WorldClient {
        view: Some(Box::new(view)),
        ..default()
    })
    .init_resource::<Battlefields>()
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>()
    .add_systems(Update, sync);
    app.update();
    let key = Key::Players(id);
    let entity = app.world().resource::<Battlefields>().fields[&key].entity;
    assert_eq!(app.world().get::<Children>(entity).unwrap().len(), 3);
    {
        let fields = app.world().resource::<Battlefields>();
        assert_eq!(fields.participant(Person::Guest(id)), Some(id));
        assert_eq!(fields.facing(Person::Guest(id)), None);
    }
    app.world_mut().resource_mut::<WorldClient>().revision += 1;
    app.update();
    assert_eq!(
        app.world().resource::<Battlefields>().fields[&key].entity,
        entity
    );
    {
        let mut client = app.world_mut().resource_mut::<WorldClient>();
        client.view.as_mut().unwrap().arenas.clear();
        client.revision += 1;
    }
    app.update();
    assert!(app.world().get_entity(entity).is_err());
    assert!(app.world().resource::<Battlefields>().fields.is_empty());
}

#[test]
fn reduced_motion_holds_the_cage_and_mote_layers_still() {
    let layer = Orbit {
        speed: -0.23,
        phase: 0.84,
    };
    assert_eq!(layer.pose(0., true), layer.pose(35., true));
    assert_ne!(layer.pose(0., false), layer.pose(35., false));
}
