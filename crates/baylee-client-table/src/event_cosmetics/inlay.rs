//! A deck's public rank follows physical backs, including a default sleeve.
//! A second printed face never has a `HiddenPreview` and gets no inlay.
use super::HiddenPreview;
use crate::rank_art::table::{Engravings, Standings, trim};
use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Inlay {
    #[uniform(0)]
    design: Vec4,
    #[texture(1)]
    #[sampler(2)]
    atlas: Handle<Image>,
}

impl UiMaterial for Inlay {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/back_inlay.wesl".into()
    }
}

#[derive(Component)]
struct Mounted(Entity, AssetId<Inlay>);

pub(super) fn install(app: &mut App) {
    app.add_plugins(UiMaterialPlugin::<Inlay>::default())
        .add_systems(Update, dress.after(super::apply_previews));
}

/// One weak cache entry per seat, independent of how many cards were drawn.
/// The UI releases the assets when the last visible back goes away.
fn dress(
    mut commands: Commands,
    (atlas, ranks): (Option<Res<Engravings>>, Option<Res<Standings>>),
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut assets: ResMut<Assets<Inlay>>,
    mut cache: Local<[Option<AssetId<Inlay>>; 8]>,
    slots: Query<(Entity, &HiddenPreview, Option<&Mounted>)>,
    detached: Query<(Entity, &Mounted), Without<HiddenPreview>>,
) {
    for (entity, mounted) in &detached {
        commands.entity(mounted.0).try_despawn();
        commands.entity(entity).remove::<Mounted>();
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (entity, owner, current) in &slots {
        let mut design = trim(ranks.as_ref().and_then(|r| r.of(owner.0).deck));
        if still {
            design.y = 0.0;
        }
        let Some(atlas) = atlas.as_deref().filter(|_| design.w > 0.0) else {
            if let Some(old) = current {
                commands.entity(old.0).try_despawn();
                commands.entity(entity).remove::<Mounted>();
            }
            continue;
        };
        let Some(shared) = cache.get_mut(usize::from(owner.0.get())) else {
            continue;
        };
        let matching = shared.filter(|id| {
            assets
                .get(*id)
                .is_some_and(|surface| surface.design == design && surface.atlas == atlas.0)
        });
        if current.is_some_and(|old| Some(old.1) == matching) {
            continue;
        }
        let handle = matching
            .and_then(|id| assets.get_strong_handle(id))
            .unwrap_or_else(|| {
                assets.add(Inlay {
                    design,
                    atlas: atlas.0.clone(),
                })
            });
        let id = handle.id();
        *shared = Some(id);
        let child = if let Some(old) = current {
            commands.entity(old.0).insert(MaterialNode(handle));
            old.0
        } else {
            commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        right: px(0),
                        top: px(0),
                        bottom: px(0),
                        ..default()
                    },
                    MaterialNode(handle),
                    ZIndex(1),
                    Pickable::IGNORE,
                    ChildOf(entity),
                ))
                .id()
        };
        commands.entity(entity).insert(Mounted(child, id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rank_art::RankArt;
    use baylee_core::ids::PlayerId;

    #[test]
    fn only_physical_backs_share_the_owners_deck_engraving_and_release_it_on_reveal() {
        let mut app = App::new();
        let mut ranks = Standings::default();
        ranks.0[0].deck = RankArt::deck_frame("champion", None, Some(1));
        ranks.0[1].player = ranks.0[0].deck;
        app.insert_resource(ranks)
            .insert_resource(Engravings(Handle::default()))
            .init_resource::<Assets<Inlay>>()
            .add_systems(Update, dress);
        let [first, second, other] =
            [0, 0, 1].map(|n| app.world_mut().spawn(HiddenPreview(PlayerId::new(n))).id());
        let printed = app.world_mut().spawn(crate::flip::Side::Back).id();
        app.update();
        let mount = |app: &App, id| app.world().get::<Mounted>(id).map(|m| (m.0, m.1));
        let (child, material) = mount(&app, first).unwrap();
        assert_eq!(mount(&app, second).unwrap().1, material);
        assert!(mount(&app, other).is_none());
        assert!(mount(&app, printed).is_none());
        app.world_mut().entity_mut(first).remove::<HiddenPreview>();
        app.update();
        assert!(mount(&app, first).is_none());
        assert!(app.world().get_entity(child).is_err());
        app.world_mut().insert_resource(Standings::default());
        app.update();
        assert!(mount(&app, second).is_none());
    }
}
