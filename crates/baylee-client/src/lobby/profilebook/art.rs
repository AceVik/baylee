//! The book's pictures: asked for while the home stands, so that a book opens
//! with its paper, and shown once they are there.
use crate::lobby::home::scene::{MASTER_PICTURE, SETTLE};
use crate::sizes::Sizes;
use bevy::asset::LoadState;
use bevy::prelude::*;

pub(super) const RIBBON: &str = "scenes/lobby/book-ribbon.webp";

/// The plate and the ribbon, once they were asked for.
#[derive(Resource, Default)]
pub(super) struct Art {
    asked: Option<[Handle<Image>; 2]>,
    /// For how many frames the plate has been there.
    settled: u8,
}

impl Art {
    /// Whether the paper is there to write on, or will never come. In the
    /// home it is the home that draws it: `drawn` says whether it can.
    pub(super) fn ready(&self, server: &AssetServer, drawn: bool) -> bool {
        self.asked.as_ref().is_none_or(|[plate, _]| {
            let state = server.get_load_state(plate.id());
            matches!(state, Some(LoadState::Failed(_))) || drawn && self.settled >= SETTLE
        })
    }
}

/// Asks for both once the front door has its own pictures, and counts the
/// frames the plate has had to reach the graphics card.
pub(super) fn fetch(
    server: Option<Res<AssetServer>>,
    mut sizes: ResMut<Sizes>,
    front: Option<Res<crate::vista::VistaArt>>,
    mut art: ResMut<Art>,
) {
    let Some((server, front)) = server.zip(front) else {
        return;
    };
    let Some([plate, _]) = &art.asked else {
        if front.ready(&server) != Ok(false) {
            art.asked = Some([sizes.colours(&server, MASTER_PICTURE), server.load(RIBBON)]);
        }
        return;
    };
    if art.settled < SETTLE && sizes.are_there(&server, plate) {
        art.settled += 1;
    }
}

/// A picture that is seen once it is there: no box stands in its place.
#[derive(Component)]
pub(super) struct Arriving {
    image: Handle<Image>,
    tint: Color,
    /// The part of the picture that is shown, in its pixels; all of it
    /// without one.
    cut: Option<Rect>,
}

/// Lays a picture into a node as soon as it has arrived.
pub(super) fn into(
    c: &mut Commands,
    node: Entity,
    path: impl Into<bevy::asset::AssetPath<'static>> + Send + 'static,
    tint: Color,
    cut: Option<Rect>,
) {
    c.queue(move |world: &mut World| {
        let image = world
            .get_resource::<AssetServer>()
            .map(|server| server.load::<Image>(path));
        if let (Some(image), Ok(mut node)) = (image, world.get_entity_mut(node)) {
            node.insert(Arriving { image, tint, cut });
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
                    rect: arriving.cut,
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
        let plate = server.add(Image::default());
        let mut art = Art::default();
        assert!(art.ready(server, false));
        art.asked = Some([plate.clone(), plate]);
        assert!(!art.ready(server, true));
        art.settled = SETTLE;
        assert!(art.ready(server, true));
        assert!(!art.ready(server, false));
    }
}
