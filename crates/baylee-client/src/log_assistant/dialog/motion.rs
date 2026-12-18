//! The standard shell animates entry across rebuilds. Preserve only the
//! rendered surface for a fast exit, never the draft or its network job.
use super::{Kit, Questions, Root, paragraph, surfaces};
use baylee_client_kit::{
    motion::{self, ReduceMotion},
    tokens,
};
use bevy::{
    prelude::*,
    ui::{UiSystems, Val2},
};

#[derive(Component)]
struct Pulse(f32);

pub(super) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        animate
            .after(surfaces::animate_modals)
            .before(UiSystems::Prepare)
            .before(UiSystems::Content)
            .before(UiSystems::Layout)
            .before(UiSystems::Stack),
    );
}

pub(super) fn waiting(commands: &mut Commands, kit: Kit, progress: &str) -> Entity {
    let panel = surfaces::panel(commands, kit, percent(100));
    let caption = paragraph(commands, kit, progress, false);
    let wave = commands
        .spawn(Node {
            height: px(16),
            width: percent(100),
            align_items: AlignItems::Center,
            column_gap: px(4),
            ..default()
        })
        .id();
    for i in 0..24_u16 {
        let bar = commands
            .spawn((
                Node {
                    flex_grow: 1.,
                    height: px(8),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(tokens::ACCENT),
                Pulse(f32::from(i) * 0.46),
            ))
            .id();
        commands.entity(wave).add_child(bar);
    }
    commands.entity(panel).add_children(&[caption, wave]);
    panel
}

#[allow(clippy::too_many_arguments)] // Bevy system parameters
fn animate(
    mut commands: Commands,
    time: Option<Res<Time>>,
    reduce: Option<Res<ReduceMotion>>,
    q: Res<Questions>,
    mut roots: Query<(Entity, &Children, &mut BackgroundColor), With<Root>>,
    mut transforms: Query<&mut UiTransform>,
    mut pulse: Query<(&Pulse, &mut BackgroundColor), Without<Root>>,
    mut exit: Local<f32>,
) {
    let still = ReduceMotion::on(reduce.as_deref());
    if q.open {
        *exit = 0.;
        let t = time.as_deref().map_or(0., Time::elapsed_secs);
        for (bar, mut ink) in &mut pulse {
            let amount = if still {
                0.6
            } else {
                0.5 + 0.5 * (bar.0 - t * 5.).sin()
            };
            ink.set_if_neq(BackgroundColor(
                tokens::ACCENT.with_alpha(0.20 + 0.8 * amount),
            ));
        }
        return;
    }
    if roots.is_empty() {
        return;
    }
    *exit = motion::step(
        *exit,
        0.11,
        time.as_deref().map_or(1., Time::delta_secs),
        still,
    );
    for (root, children, mut scrim) in &mut roots {
        if *exit >= 1. {
            commands.entity(root).try_despawn();
            continue;
        }
        scrim.0 = tokens::SCRIM.with_alpha(tokens::SCRIM.alpha() * (1. - *exit));
        for child in children.iter() {
            if let Ok(mut tf) = transforms.get_mut(child) {
                tf.translation = Val2::px(0., 12. * exit.powi(2));
                tf.scale = Vec2::splat(motion::shutting(*exit));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_is_brief_and_reduced_motion_removes_the_sheet_immediately() {
        for still in [true, false] {
            let mut app = App::new();
            app.init_resource::<Questions>()
                .init_resource::<Time>()
                .insert_resource(ReduceMotion(still))
                .add_systems(Update, animate);
            let surface = app.world_mut().spawn(UiTransform::default()).id();
            let veil = app
                .world_mut()
                .spawn((Root, BackgroundColor(tokens::SCRIM)))
                .add_child(surface)
                .id();
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(60));
            app.update();
            assert_eq!(app.world().get_entity(veil).is_err(), still);
            app.update();
            assert!(app.world().get_entity(veil).is_err());
        }
    }
}
