//! A shared material: the approved portrait stays intact; light moves around it.
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

#[derive(Component)]
pub(in crate::lobby) struct Cloud {
    pub front: bool,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(crate) struct CloudMaterial {
    #[uniform(0)]
    feel: Vec4,
    #[texture(1)]
    #[sampler(2)]
    portrait: Handle<Image>,
}
impl UiMaterial for CloudMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/memorial.wesl".into()
    }
}
#[derive(Resource)]
pub(crate) struct CloudArt {
    pub cloud: Handle<CloudMaterial>,
    pub logo: Handle<CloudMaterial>,
}
pub(crate) struct CloudPlugin;
impl Plugin for CloudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, super::album::reading_keys);
        if !app.world().contains_resource::<AssetServer>() {
            return;
        }
        app.add_plugins(UiMaterialPlugin::<CloudMaterial>::default());
        let assets = app.world().resource::<AssetServer>();
        // The portrait belongs to the lobby, not the front-door logo. Avoid
        // downloading it before the player enters on the browser.
        let portrait = if cfg!(target_arch = "wasm32") {
            Handle::default()
        } else {
            assets.load("scenes/baylee-cloud.png")
        };
        let logo = assets.load("brand/baylee-logo.png");
        let mut materials = app.world_mut().resource_mut::<Assets<CloudMaterial>>();
        let cloud = materials.add(CloudMaterial {
            feel: Vec4::ZERO,
            portrait,
        });
        let logo = materials.add(CloudMaterial {
            feel: Vec4::ZERO,
            portrait: logo,
        });
        app.insert_resource(CloudArt { cloud, logo })
            .add_systems(Update, animate)
            .add_systems(PostUpdate, layout.after(bevy::ui::UiSystems::Layout));
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, load_portrait);
        if crate::quality::MOBILE {
            app.add_systems(OnEnter(crate::DuelPhase::Playing), give_back)
                .add_systems(OnExit(crate::DuelPhase::Playing), read_again);
        }
    }
}

/// A phone has no memory for the two pictures while a game is played
/// ([`crate::lobby::home::scene::rest_at_a_table`]).
fn give_back(art: Res<CloudArt>, mut materials: ResMut<Assets<CloudMaterial>>) {
    for handle in [&art.cloud, &art.logo] {
        if let Some(mut material) = materials.get_mut(handle) {
            material.portrait = Handle::default();
        }
    }
}

/// Reads them again as the game ends, before the lobby is shown.
fn read_again(
    art: Res<CloudArt>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<CloudMaterial>>,
) {
    for (handle, path) in [
        (&art.cloud, "scenes/baylee-cloud.png"),
        (&art.logo, "brand/baylee-logo.png"),
    ] {
        if let Some(mut material) = materials.get_mut(handle) {
            material.portrait = assets.load(path);
        }
    }
}

/// Request the portrait when its lobby or memorial first becomes visible.
#[cfg(any(target_arch = "wasm32", test))]
fn load_portrait(
    front: Res<crate::vista::FrontScene>,
    state: Res<crate::lobby::LobbyState>,
    assets: Res<AssetServer>,
    art: Res<CloudArt>,
    mut materials: ResMut<Assets<CloudMaterial>>,
    mut requested: Local<bool>,
) {
    if *requested || (front.shown && !front.entering && !state.memorial.open) {
        return;
    }
    if let Some(mut material) = materials.get_mut(&art.cloud) {
        material.portrait = assets.load("scenes/baylee-cloud.png");
        *requested = true;
    }
}

#[allow(clippy::too_many_arguments)] // One retained material, input and the existing motion policy.
fn animate(
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    state: Res<crate::lobby::LobbyState>,
    quality: Option<Res<crate::quality::InUse>>,
    resting: Option<Res<crate::quality::Resting>>,
    focus: Res<InputFocus>,
    ring: Res<InputFocusVisible>,
    clouds: Query<(Entity, &Hovered, &Cloud)>,
    art: Res<CloudArt>,
    mut materials: ResMut<Assets<CloudMaterial>>,
    mut glow: Local<f32>,
) {
    let active = !state.memorial.open
        && clouds
            .iter()
            .any(|(e, h, c)| !c.front && (h.0 || (ring.0 && focus.get() == Some(e))));
    let still = crate::quality::ambient_still(prefs.all().reduce_motion, quality.as_deref());
    let target = if active { 1.0 } else { 0.0 };
    *glow = if still || (*glow - target).abs() < 0.001 {
        target
    } else {
        *glow + (target - *glow) * (1.0 - (-7.5 * time.delta_secs()).exp())
    };
    let moving = !still && !resting.is_some_and(|r| r.0);
    let motion = if moving { 1.0 } else { 0.0 };
    for (handle, is_logo) in [(&art.cloud, 0.0), (&art.logo, 1.0)] {
        let feel = Vec4::new(*glow, is_logo, motion, 0.0);
        if materials.get(handle).is_some_and(|m| m.feel != feel)
            && let Some(mut material) = materials.get_mut(handle)
        {
            material.feel = feel;
        }
    }
}

/// Keep the interior cloud in the bottom-left footer strip without letting her
/// dedication fall below the viewport. The front-door logo is sized by its flex
/// column (`front/mod.rs`).
fn layout(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    scale: Option<Res<UiScale>>,
    mut clouds: Query<(&Cloud, &mut Node, &mut Visibility)>,
) {
    let Ok(window) = windows.single() else { return };
    let (width, height) = crate::hud::scale::desktop_dimensions(window, scale.as_deref());
    for (cloud, mut node, mut visible) in &mut clouds {
        if cloud.front {
            continue;
        }
        let size = ((super::CLOUD_FOOTER - 44.0) * 1.5).min(width - 24.0);
        let (left, top) = (12.0, height - size / 1.5 - 44.0);
        let wanted = (Val::Px(left), Val::Px(top), Val::Px(size));
        if (node.left, node.top, node.width) == wanted {
            visible.set_if_neq(Visibility::Inherited);
        }
        if (node.left, node.top, node.width) != wanted {
            node.left = wanted.0;
            node.top = wanted.1;
            node.width = wanted.2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with_portrait() -> (App, Handle<CloudMaterial>) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<CloudMaterial>()
            .init_resource::<crate::vista::FrontScene>()
            .insert_resource(crate::lobby::LobbyState::from_settings(
                crate::settings::ClientSettings::default(),
            ))
            .add_systems(Update, load_portrait);
        let cloud = app
            .world_mut()
            .resource_mut::<Assets<CloudMaterial>>()
            .add(CloudMaterial {
                feel: Vec4::ZERO,
                portrait: Handle::default(),
            });
        app.insert_resource(CloudArt {
            cloud: cloud.clone(),
            logo: Handle::default(),
        });
        (app, cloud)
    }

    #[test]
    fn browser_portrait_waits_for_the_lobby_and_is_requested_once() {
        let (mut app, cloud) = app_with_portrait();
        app.update();
        assert_eq!(
            app.world()
                .resource::<Assets<CloudMaterial>>()
                .get(&cloud)
                .unwrap()
                .portrait,
            Handle::default()
        );
        app.world_mut()
            .resource_mut::<crate::vista::FrontScene>()
            .entering = true;
        app.update();
        let requested = app
            .world()
            .resource::<Assets<CloudMaterial>>()
            .get(&cloud)
            .unwrap()
            .portrait
            .clone();
        assert_ne!(requested, Handle::default());
        app.update();
        assert_eq!(
            app.world()
                .resource::<Assets<CloudMaterial>>()
                .get(&cloud)
                .unwrap()
                .portrait,
            requested
        );
    }

    #[test]
    fn browser_portrait_also_loads_for_memorial_from_sign_in() {
        let (mut app, cloud) = app_with_portrait();
        app.world_mut()
            .resource_mut::<crate::lobby::LobbyState>()
            .memorial
            .open = true;
        app.update();
        assert_ne!(
            app.world()
                .resource::<Assets<CloudMaterial>>()
                .get(&cloud)
                .unwrap()
                .portrait,
            Handle::default()
        );
    }
}
