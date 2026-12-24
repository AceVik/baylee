//! The book's pictures: asked for while the home stands, so that a book opens
//! with its paper, and shown once they are there.
use crate::lobby::home::scene::MASTER_PICTURE;
use bevy::asset::LoadState;
use bevy::prelude::*;

pub(super) const RIBBON: &str = "scenes/lobby/book-ribbon.webp";

/// The plate and the ribbon, once they were asked for.
#[derive(Resource, Default)]
pub(super) struct Art(Option<[Handle<Image>; 2]>);

impl Art {
    /// Whether the paper is there to write on, or will never come. In the
    /// home it is the home that draws it: `drawn` says whether it can.
    pub(super) fn ready(&self, server: &AssetServer, drawn: bool) -> bool {
        self.0.as_ref().is_none_or(|[plate, _]| {
            let state = server.get_load_state(plate.id());
            matches!(state, Some(LoadState::Failed(_))) || drawn && server.is_loaded(plate.id())
        })
    }
}

/// Asks for both once the front door has its own pictures.
pub(super) fn fetch(
    server: Option<Res<AssetServer>>,
    front: Option<Res<crate::vista::VistaArt>>,
    mut art: ResMut<Art>,
) {
    let Some((server, front)) = server.zip(front).filter(|_| art.0.is_none()) else {
        return;
    };
    if front.ready(&server) != Ok(false) {
        art.0 = Some([server.load(MASTER_PICTURE), server.load(RIBBON)]);
    }
}

/// A picture that is seen once it is there: no box stands in its place.
#[derive(Component)]
pub(super) struct Arriving {
    image: Handle<Image>,
    tint: Color,
}

/// Lays a picture into a node as soon as it has arrived.
pub(super) fn into(c: &mut Commands, node: Entity, path: &'static str, tint: Color) {
    c.queue(move |world: &mut World| {
        let image = world
            .get_resource::<AssetServer>()
            .map(|server| server.load::<Image>(path));
        if let (Some(image), Ok(mut node)) = (image, world.get_entity_mut(node)) {
            node.insert(Arriving { image, tint });
        }
    });
}

pub(super) fn arrive(
    mut commands: Commands,
    images: Option<Res<Assets<Image>>>,
    nodes: Query<(Entity, &Arriving)>,
) {
    let Some(images) = images else { return };
    for (node, arriving) in &nodes {
        if images.contains(arriving.image.id()) {
            commands
                .entity(node)
                .try_remove::<Arriving>()
                .try_insert(ImageNode {
                    image: arriving.image.clone(),
                    color: arriving.tint,
                    ..default()
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A book waits for a plate that is on its way, and for the home to have
    /// it on the wall; it doesn't wait for one nobody asked for.
    #[test]
    fn a_book_waits_for_its_paper() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>();
        let server = app.world().resource::<AssetServer>();
        assert!(Art::default().ready(server, false));
        let here = server.add(Image::default());
        let coming = app.world().resource::<Assets<Image>>().reserve_handle();
        let art = Art(Some([coming.clone(), coming]));
        assert!(!art.ready(server, true));
        app.update();
        let server = app.world().resource::<AssetServer>();
        let art = Art(Some([here.clone(), here]));
        assert!(art.ready(server, true));
        assert!(!art.ready(server, false));
    }
}
