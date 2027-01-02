//! Retained image placeholders. Loading never rebuilds the card or its parent list.
use crate::cardmat::CardUiMaterial;
use bevy::prelude::*;
use bevy::ui::px;

/// A small spinner, also used by the printing catalog refresh action.
#[derive(Component)]
pub struct Spinner;

/// A picture of the room itself and no card: what it hangs on is seen until it
/// is there, and no placeholder lies over it.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Scenery;

/// Marks a card node whose picture is still loading, with the overlay and spinner shown over it and whether the load failed.
#[derive(Component)]
pub struct AwaitingImage {
    image: bevy::asset::AssetId<Image>,
    overlay: Entity,
    indicator: Entity,
    failed: bool,
}

/// Eight dots avoid depending on a font being ready before an image can load.
pub fn spinner(commands: &mut Commands, size: f32) -> Entity {
    let root = commands
        .spawn((
            Spinner,
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for i in 0..8_u8 {
        let angle = f32::from(i) * std::f32::consts::TAU / 8.0;
        let dot = size * 0.13;
        commands.entity(root).with_child((
            Node {
                position_type: PositionType::Absolute,
                left: px(size * (0.5 + angle.cos() * 0.36) - dot * 0.5),
                top: px(size * (0.5 + angle.sin() * 0.36) - dot * 0.5),
                width: px(dot),
                height: px(dot),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::srgba(0.65, 0.83, 0.88, 0.2 + f32::from(i) * 0.1)),
            Pickable::IGNORE,
        ));
    }
    root
}

/// Turns every [`Spinner`] by the time elapsed, or holds it still under reduced motion.
pub fn spin(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut nodes: Query<&mut UiTransform, With<Spinner>>,
) {
    let angle = if prefs.is_some_and(|p| p.all().reduce_motion) {
        0.0
    } else {
        time.elapsed_secs() * 2.5
    };
    for mut node in &mut nodes {
        node.rotation = Rot2::radians(angle);
    }
}

fn mark_failed_overlay(
    commands: &mut Commands,
    entity: Entity,
    image_id: AssetId<Image>,
    waiting: &AwaitingImage,
) {
    commands.entity(waiting.indicator).try_despawn();
    let overlay_id = waiting.overlay;
    commands.queue_silenced(move |world: &mut World| {
        let mut marks = Vec::with_capacity(2);
        for radians in [-0.78_f32, 0.78_f32] {
            marks.push(
                world
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            width: px(18),
                            height: px(2),
                            ..default()
                        },
                        UiTransform::from_rotation(Rot2::radians(radians)),
                        BackgroundColor(Color::srgb(0.65, 0.73, 0.78)),
                        Pickable::IGNORE,
                    ))
                    .id(),
            );
        }
        if let Ok(mut overlay_mut) = world.get_entity_mut(overlay_id) {
            overlay_mut.add_children(&marks);
            if let Ok(mut card_mut) = world.get_entity_mut(entity) {
                card_mut.insert(AwaitingImage {
                    image: image_id,
                    overlay: overlay_id,
                    indicator: overlay_id,
                    failed: true,
                });
            }
        } else {
            for mark in marks {
                let _ = world.despawn(mark);
            }
        }
    });
}

/// Puts a spinner over each card node whose picture is not loaded yet, a cross over one whose load failed, and removes the overlay once the picture is there.
#[allow(clippy::type_complexity)]
pub fn images(
    mut commands: Commands,
    images: Res<Assets<Image>>,
    materials: Res<Assets<CardUiMaterial>>,
    server: Res<AssetServer>,
    nodes: Query<
        (
            Entity,
            Option<&MaterialNode<CardUiMaterial>>,
            Option<&ImageNode>,
            Option<&AwaitingImage>,
        ),
        (
            Or<(With<MaterialNode<CardUiMaterial>>, With<ImageNode>)>,
            Without<Scenery>,
        ),
    >,
) {
    for (entity, material, plain, waiting) in &nodes {
        let art = material
            .and_then(|m| materials.get(&m.0))
            .and_then(|m| m.art.as_ref())
            .or_else(|| plain.map(|p| &p.image));
        let pending = art.is_some_and(|h| !images.contains(h.id()));
        if !pending {
            if let Some(waiting) = waiting {
                commands.entity(waiting.overlay).try_despawn();
                commands.entity(entity).try_remove::<AwaitingImage>();
            }
            continue;
        }
        let failed = art.is_some_and(|h| {
            matches!(
                server.get_load_state(h.id()),
                Some(bevy::asset::LoadState::Failed(_))
            )
        });
        let Some(image_id) = art.map(Handle::id) else {
            continue;
        };
        let waiting = waiting.filter(|waiting| {
            if waiting.image == image_id && (!waiting.failed || failed) {
                return true;
            }
            commands.entity(waiting.overlay).try_despawn();
            false
        });
        if let Some(waiting) = waiting {
            if failed && !waiting.failed {
                mark_failed_overlay(&mut commands, entity, image_id, waiting);
            }
            continue;
        }
        let overlay = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: px(0),
                    bottom: px(0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(8)),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.055, 0.085, 0.12)),
                BorderColor::all(Color::srgb(0.23, 0.34, 0.39)),
                // Over the picture that is not there and under everything that
                // stands on it: a sign or a count says the same without it.
                ZIndex(-1),
                Pickable::IGNORE,
            ))
            .id();
        let spinner = spinner(&mut commands, 22.0);
        commands.entity(overlay).add_child(spinner);
        commands.queue_silenced(move |world: &mut World| {
            if let Ok(mut card_mut) = world.get_entity_mut(entity) {
                card_mut.add_child(overlay).insert(AwaitingImage {
                    image: image_id,
                    overlay,
                    indicator: spinner,
                    failed: false,
                });
            } else if let Ok(overlay_mut) = world.get_entity_mut(overlay) {
                overlay_mut.despawn();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_pending_art_replaces_its_loading_state_in_place() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<CardUiMaterial>()
            .add_systems(Update, images);
        let first = app.world().resource::<Assets<Image>>().reserve_handle();
        let second = app.world().resource::<Assets<Image>>().reserve_handle();
        let card = app.world_mut().spawn(ImageNode::new(first)).id();
        app.update();
        let old = app.world().get::<AwaitingImage>(card).unwrap().overlay;
        app.world_mut()
            .entity_mut(card)
            .insert(ImageNode::new(second.clone()));
        app.update();
        let waiting = app.world().get::<AwaitingImage>(card).unwrap();
        assert_eq!(waiting.image, second.id());
        assert_ne!(waiting.overlay, old);
        assert!(app.world().get_entity(old).is_err());
        assert!(!waiting.failed);
    }

    /// A picture that never comes must not take the sign of a card nobody can
    /// play with it, nor how many copies there are.
    #[test]
    fn what_stands_on_a_picture_stays_over_its_placeholder() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<CardUiMaterial>()
            .add_systems(Update, images);
        let art = app.world().resource::<Assets<Image>>().reserve_handle();
        let card = app.world_mut().spawn(ImageNode::new(art)).id();
        let sign = app.world_mut().spawn((Node::default(), ChildOf(card))).id();
        app.update();
        let overlay = app.world().get::<AwaitingImage>(card).unwrap().overlay;
        let height = |node| app.world().get::<ZIndex>(node).map_or(0, |z| z.0);
        assert_eq!(app.world().get::<ChildOf>(overlay).unwrap().parent(), card);
        assert!(height(overlay) < height(sign));
    }

    #[test]
    fn a_loading_card_keeps_its_placeholder_until_the_image_arrives() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<CardUiMaterial>()
            .add_systems(Update, images);
        let handle = app.world().resource::<Assets<Image>>().reserve_handle();
        let card = app.world_mut().spawn(ImageNode::new(handle.clone())).id();
        app.update();
        let overlay = app.world().get::<AwaitingImage>(card).unwrap().overlay;
        app.update();
        assert_eq!(
            app.world().get::<AwaitingImage>(card).unwrap().overlay,
            overlay
        );
        app.world_mut()
            .resource_mut::<Assets<Image>>()
            .insert(handle.id(), Image::default())
            .unwrap();
        app.update();
        assert!(app.world().get::<AwaitingImage>(card).is_none());
        assert!(app.world().get_entity(overlay).is_err());
        assert!(app.world().get_entity(card).is_ok());
    }
}
