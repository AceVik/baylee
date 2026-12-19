//! One transient, non-interactive surface per loss. Its shader is first
//! drawn on a transparent pixel under the loading cover.
use super::{Burst, Bursts, DURATION, SPEED};
use crate::{DuelPhase, DuelSet, table::DuelStage};
use baylee_core::ids::PlayerId;
use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

#[derive(Asset, AsBindGroup, TypePath, Clone)]
struct Wave {
    #[uniform(0)]
    source: Vec4,
}

impl UiMaterial for Wave {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/elimination.wesl".into()
    }
}

#[derive(Component)]
struct Pulse(Option<PlayerId>);

pub(super) fn install(app: &mut App) {
    app.add_plugins(UiMaterialPlugin::<Wave>::default())
        .add_systems(OnEnter(DuelPhase::Opening), prime)
        .add_systems(
            Update,
            draw.after(super::watch)
                .in_set(DuelSet::Present)
                .run_if(in_state(DuelPhase::Playing).or_else(in_state(DuelPhase::Finished))),
        );
}

fn prime(mut commands: Commands, mut waves: ResMut<Assets<Wave>>) {
    commands.spawn((
        Pulse(None),
        DuelStage,
        Node {
            width: px(1),
            height: px(1),
            ..default()
        },
        MaterialNode(waves.add(Wave { source: Vec4::ZERO })),
        Pickable::IGNORE,
    ));
}

fn source(hit: Burst) -> Vec4 {
    let point = hit.origin / hit.size;
    let phase = if hit.age < 0. {
        1. + hit.age / super::CHARGE
    } else {
        hit.age * SPEED
    };
    Vec4::new(point.x, point.y, hit.age, phase)
}

fn draw(
    mut commands: Commands,
    bursts: Res<Bursts>,
    mut waves: ResMut<Assets<Wave>>,
    drawn: Query<(Entity, &Pulse, &MaterialNode<Wave>)>,
) {
    for (entity, pulse, handle) in &drawn {
        if let Some(hit) = pulse.0.and_then(|owner| bursts.hit(owner))
            && hit.age < DURATION
        {
            if let Some(mut wave) = waves.get_mut(&handle.0) {
                wave.source = source(hit);
            }
        } else {
            commands.entity(entity).despawn();
        }
    }
    for &(id, hit) in &bursts.hits {
        if hit.age >= DURATION || drawn.iter().any(|(_, pulse, _)| pulse.0 == Some(id)) {
            continue;
        }
        commands.spawn((
            Pulse(Some(id)),
            DuelStage,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            MaterialNode(waves.add(Wave {
                source: source(hit),
            })),
            ZIndex(6),
            Pickable::IGNORE,
        ));
    }
}
