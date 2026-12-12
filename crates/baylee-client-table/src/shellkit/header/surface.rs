//! The shell header's shared animated surface.

#[allow(clippy::wildcard_imports)] // the header module's shared vocabulary
use super::*;

/// A restrained view of the ambient scene through every header and strip.
pub(super) const OPACITY: f32 = 0.92;

/// Marks the top header bar (`false`) or seated strip (`true`) to receive a
/// continuously animated silk-aurora background shader surface.
#[derive(Component, Clone, Copy, Debug)]
pub struct HeaderSurface(pub bool);

/// Marks a [`HeaderSurface`] whose shader child has already been attached.
#[derive(Component)]
pub struct HeaderSurfaceDressed;

/// Extend the material, bottom rule and shadow across the cutout gutters.
/// Equal inner padding keeps every control at its original safe coordinate.
#[derive(Component)]
pub(super) struct FullWidthBand(pub(super) f32);

fn extend_bands(
    windows: Query<&Window>,
    scale: Option<Res<UiScale>>,
    edges: Option<Res<crate::hud::scale::SafeEdges>>,
    mut bands: Query<(&FullWidthBand, &mut Node)>,
) {
    let (Some(edges), Ok(window)) = (edges, windows.single()) else {
        return;
    };
    let scale = scale.as_deref().map_or(1., |s| s.0.min(1.));
    let inset = edges.margin(window, scale).x;
    let width = if inset > 0. {
        Val::Px(window.width() / scale)
    } else {
        Val::Percent(100.)
    };
    for (band, mut node) in &mut bands {
        let edge = Val::Px(-inset);
        if node.width != width || node.margin.left != edge {
            node.width = width;
            node.margin.left = edge;
            node.margin.right = edge;
            node.padding.left = Val::Px(band.0 + inset);
            node.padding.right = Val::Px(band.0 + inset);
        }
    }
}

/// Attaches the silk-aurora shader child to `bar` in `world` if `AmbienceMaterial`
/// assets are available and `bar` has not yet been dressed.
pub(super) fn dress_bar_world(world: &mut World, bar: Entity, is_strip: bool) {
    if world.get_entity(bar).is_err() || world.get::<HeaderSurfaceDressed>(bar).is_some() {
        return;
    }
    let still = crate::quality::ambient_still(
        world
            .get_resource::<crate::prefs::Prefs>()
            .is_some_and(|p| p.all().reduce_motion),
        world.get_resource::<crate::quality::InUse>(),
    );
    let Some(mut materials) = world.get_resource_mut::<Assets<crate::ambience::AmbienceMaterial>>()
    else {
        return;
    };
    let (low, high, pad, seed) = if is_strip {
        (
            Color::srgba(0.08, 0.13, 0.19, OPACITY),
            Color::srgba(0.19, 0.32, 0.43, OPACITY),
            2.2,
            2.1,
        )
    } else {
        (
            Color::srgba(0.08, 0.12, 0.17, OPACITY),
            Color::srgba(0.18, 0.31, 0.42, OPACITY),
            2.0,
            1.7,
        )
    };
    let energy = if still { 0.0 } else { 1.0 };
    let handle = materials.add(crate::ambience::AmbienceMaterial {
        params: crate::ambience::AmbienceParams {
            low: LinearRgba::from(low).to_f32_array().into(),
            high: LinearRgba::from(high).to_f32_array().into(),
            energy,
            seed,
            aspect: 12.0,
            pad,
        },
    });
    let surface = world
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                right: px_fixed(0.0),
                top: px_fixed(0.0),
                bottom: px_fixed(0.0),
                ..default()
            },
            MaterialNode(handle),
            crate::ambience::Ambient { energy: 1.0 },
            Pickable::IGNORE,
        ))
        .id();
    if let Ok(mut bar_ent) = world.get_entity_mut(bar) {
        bar_ent
            .insert((HeaderSurfaceDressed, BackgroundColor(Color::NONE)))
            .insert_children(0, &[surface]);
    } else if let Ok(orphan) = world.get_entity_mut(surface) {
        orphan.despawn();
    }
}

/// Attaches the continuous silk-aurora ambient material to any newly spawned
/// [`HeaderSurface`] (top navigation bar or seated strip).
fn dress_header_surfaces(
    mut commands: Commands,
    bars: Query<(Entity, &HeaderSurface), Without<HeaderSurfaceDressed>>,
) {
    for (bar, kind) in &bars {
        let is_strip = kind.0;
        commands.queue(move |world: &mut World| {
            dress_bar_world(world, bar, is_strip);
        });
    }
}

/// Loads the cuts and keeps the marks sharp.
pub fn install(app: &mut App) {
    if let Some(assets) = app.world().get_resource::<AssetServer>() {
        let art = BrandArt(LOGO_CUTS.map(|(_, path)| assets.load(path)));
        app.insert_resource(art);
    }
    app.add_systems(
        PostUpdate,
        (dress_header_surfaces, extend_bands)
            .before(bevy::ui::UiSystems::Prepare)
            .before(bevy::ui::UiSystems::Content)
            .before(bevy::ui::UiSystems::Layout)
            .before(bevy::ui::UiSystems::Stack)
            .before(bevy::asset::AssetEventSystems),
    )
    .add_systems(PostUpdate, sharpen_brand.after(bevy::ui::UiSystems::Layout));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawing_a_header_or_strip_does_not_stack_opaque_backing_under_the_shader() {
        let mut app = App::new();
        app.init_resource::<Assets<crate::ambience::AmbienceMaterial>>()
            .add_systems(Update, dress_header_surfaces);
        let bars = [false, true].map(|strip| {
            app.world_mut()
                .spawn((HeaderSurface(strip), BackgroundColor(tokens::PANEL)))
                .id()
        });
        app.update();
        for bar in bars {
            let world = app.world();
            assert_eq!(world.get::<BackgroundColor>(bar).unwrap().0, Color::NONE);
            let child = world.get::<Children>(bar).unwrap()[0];
            let material = world
                .get::<MaterialNode<crate::ambience::AmbienceMaterial>>(child)
                .unwrap();
            let assets = world.resource::<Assets<crate::ambience::AmbienceMaterial>>();
            let alpha = assets.get(&material.0).unwrap().params.low.w;
            assert!(
                (0.90..=0.95).contains(&alpha),
                "slight transparency: {alpha}"
            );
        }
        // A retained header must keep its material and child on idle frames.
        app.update();
        assert_eq!(
            app.world()
                .resource::<Assets<crate::ambience::AmbienceMaterial>>()
                .len(),
            2
        );
        for bar in bars {
            assert_eq!(app.world().get::<Children>(bar).unwrap().len(), 1);
        }
    }

    #[test]
    fn despawned_header_bar_allocates_zero_materials_or_orphans() {
        fn despawn_bars(mut commands: Commands, bars: Query<Entity, With<HeaderSurface>>) {
            for bar in &bars {
                commands.entity(bar).try_despawn();
            }
        }

        let mut app = App::new();
        app.init_resource::<Assets<crate::ambience::AmbienceMaterial>>()
            .add_systems(
                Update,
                (despawn_bars, dress_header_surfaces).chain_ignore_deferred(),
            );
        app.world_mut()
            .spawn((HeaderSurface(false), BackgroundColor(tokens::PANEL)));
        app.update();
        assert_eq!(
            app.world()
                .resource::<Assets<crate::ambience::AmbienceMaterial>>()
                .len(),
            0
        );
        let world = app.world_mut();
        assert_eq!(
            world
                .query_filtered::<(), With<MaterialNode<crate::ambience::AmbienceMaterial>>>()
                .iter(world)
                .count(),
            0
        );
    }
}
