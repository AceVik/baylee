use super::setup;
use crate::{
    music::AdventureMix,
    settings::ClientSettings,
    world::audio::ambience::{Layer, Playing},
};
use baylee_client_core::{audiomix::Channel, music::Place};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Point, Zone};
use bevy::{
    audio::{Decodable, Source},
    prelude::*,
    time::TimeUpdateStrategy,
};
use std::time::Duration;

#[test]
fn the_ambience_files_have_clean_loop_boundaries() {
    for layer in [
        Layer::Market,
        Layer::Water,
        Layer::Fire,
        Layer::Forest,
        Layer::Vault,
    ] {
        let decoder = layer.source().decoder();
        assert_eq!(decoder.channels().get(), 1);
        assert_eq!(decoder.sample_rate().get(), 24_000);
        let samples: Vec<_> = decoder.collect();
        let short = matches!(layer, Layer::Fire | Layer::Water);
        assert_eq!(samples.len(), if short { 240_000 } else { 480_000 });
        let peak = samples.iter().copied().map(f32::abs).fold(0., f32::max);
        assert!((0.05..0.85).contains(&peak), "{layer:?} {peak}");
        let seam = (samples[0] - samples[samples.len() - 1]).abs();
        let largest_step = samples
            .windows(2)
            .map(|p| (p[0] - p[1]).abs())
            .fold(0., f32::max);
        assert!(seam <= largest_step, "{layer:?} {seam}");
    }
}

fn layers(app: &mut App) -> Vec<Layer> {
    app.update();
    let world = app.world_mut();
    world
        .query::<&Playing>()
        .iter(world)
        .map(|p| p.layer)
        .collect()
}

#[test]
fn crossing_a_border_changes_the_score_even_with_ambience_off() {
    let mut app = setup();
    app.world_mut()
        .resource_mut::<ClientSettings>()
        .audio
        .set_channel(Channel::Atmosphere, 0.);
    for (zone, place) in [
        (Zone::Town, Place::Adventure),
        (Zone::Meadow, Place::Meadow),
        (Zone::Capital, Place::Capital),
        (Zone::Harbor, Place::Harbor),
        (Zone::Fen, Place::Fen),
        (Zone::Ridge, Place::Ridge),
        (Zone::Frost, Place::Frost),
        (Zone::Gorge, Place::Gorge),
        (Zone::Bloom, Place::Bloom),
        (Zone::Summit, Place::Summit),
    ] {
        app.world_mut()
            .resource_mut::<WorldClient>()
            .view
            .as_mut()
            .unwrap()
            .me
            .zone = zone;
        app.update();
        assert_eq!(app.world().resource::<AdventureMix>().place, Some(place));
    }
}

#[test]
fn ambience_follows_the_listener_and_respects_the_atmosphere_channel() {
    let mut app = setup();
    app.init_resource::<Assets<AudioSource>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
    let plaza = layers(&mut app);
    assert!(plaza.contains(&Layer::Market) && plaza.contains(&Layer::Water));
    app.world_mut()
        .resource_mut::<ClientSettings>()
        .audio
        .set_channel(Channel::Atmosphere, 0.);
    assert!(layers(&mut app).is_empty());
    app.world_mut()
        .resource_mut::<ClientSettings>()
        .audio
        .set_channel(Channel::Atmosphere, 1.);
    {
        let mut client = app.world_mut().resource_mut::<WorldClient>();
        let hero = &mut client.view.as_mut().unwrap().me;
        hero.zone = Zone::Forest;
        hero.at = Point { x: 100, z: 150 };
    }
    assert_eq!(layers(&mut app), vec![Layer::Forest]);
    assert_eq!(
        app.world().resource::<AdventureMix>().place,
        Some(Place::Whisperwood)
    );
    app.world_mut()
        .resource_mut::<WorldClient>()
        .view
        .as_mut()
        .unwrap()
        .me
        .zone = Zone::Dungeon;
    let crossing = layers(&mut app);
    assert!(crossing.contains(&Layer::Forest) && crossing.contains(&Layer::Vault));
    assert_eq!(
        app.world().resource::<AdventureMix>().place,
        Some(Place::EchoVault)
    );
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(layers(&mut app), vec![Layer::Vault]);
    app.world_mut().resource_mut::<WorldClient>().phase = Phase::Duel;
    assert!(layers(&mut app).is_empty());
}
