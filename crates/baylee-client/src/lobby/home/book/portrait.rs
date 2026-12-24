//! The portrait in the book's drawn oval: the player's picture as if it were
//! drawn there in ink, or the letters they wear where they have none.

use super::{Pages, Pen};
use crate::lobby::home::words::{Face, SEPIA, font_of};
use baylee_client_core::lobby::home::Area;
use baylee_client_core::lobby::home::book::OVAL;
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

/// A picture drawn in brown ink on whatever lies under it, inside an oval.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct PortraitMaterial {
    #[texture(0)]
    #[sampler(1)]
    picture: Handle<Image>,
}

impl UiMaterial for PortraitMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/home/book/portrait.wesl".into()
    }
}

pub(in crate::lobby::home) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "portrait.wesl");
    if app.get_sub_app(bevy::render::RenderApp).is_some() {
        app.add_plugins(UiMaterialPlugin::<PortraitMaterial>::default());
    }
}

/// Hangs the portrait into its oval.
pub(super) fn hang(commands: &mut Commands, pen: &Pen, root: Entity, pages: &Pages) {
    let area = pages.fit.area(Area::of(
        OVAL.x - OVAL.w * 0.5,
        OVAL.y - OVAL.h * 0.5,
        OVAL.x + OVAL.w * 0.5,
        OVAL.y + OVAL.h * 0.5,
    ));
    let oval = commands
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(area.x0),
                top: px(area.y0),
                width: px(area.width()),
                height: px(area.height()),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let Some(picture) = pages.face.clone() else {
        // Nobody is known without a connection, and the oval stays empty.
        if pages.book.connected {
            let letters = baylee_client_core::avatar::letters(&pages.book.name);
            commands.spawn((
                ChildOf(oval),
                Text::new(letters.clone()),
                font_of(pen.fonts, Face::Name, &letters, area.height() * 0.34),
                TextColor(SEPIA),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
        }
        return;
    };
    commands.queue(move |world: &mut World| {
        let Some(mut materials) = world.get_resource_mut::<Assets<PortraitMaterial>>() else {
            return;
        };
        let material = materials.add(PortraitMaterial { picture });
        if let Ok(mut oval) = world.get_entity_mut(oval) {
            oval.insert(MaterialNode(material));
        }
    });
}
