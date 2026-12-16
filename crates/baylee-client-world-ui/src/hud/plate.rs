//! Both HUD scales use the same metalwork and the same ancestry painting.
use crate::shell::Canvas;
use baylee_world_protocol::People;
use bevy::prelude::*;

impl Canvas<'_, '_, '_> {
    pub(super) fn plate_note(&mut self, parent: Entity, value: String, ink: Color) {
        self.cmd.spawn((
            Text::new(value),
            baylee_client_kit::fonts::tf(self.kit.fonts, self.kit.m.small),
            TextColor(ink),
            TextLayout::default().with_justify(Justify::Center),
            Pickable::IGNORE,
            ChildOf(parent),
        ));
    }

    pub(super) fn plate(&mut self, parent: Entity, node: Node) -> Entity {
        let body = self.glass(parent, node);
        self.cmd.entity(body).insert((
            baylee_client_kit::glass::ground(baylee_client_kit::glass::Density::Clear),
            BorderColor::all(Color::srgba(0.78, 0.68, 0.51, 0.38)),
        ));
        body
    }

    pub(super) fn medallion(&mut self, parent: Entity, people: People, size: f32) {
        let side = self.kit.m.px(size);
        let mount = self.node(
            parent,
            Node {
                width: side,
                height: side,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        for (extent, image) in [
            (85., self.art.portrait(people)),
            (100., self.art.bezel.clone()),
        ] {
            let layer = self.node(
                mount,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(extent),
                    height: Val::Percent(extent),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
            );
            self.cmd.entity(layer).insert(ImageNode {
                color: if extent == 100. {
                    Color::srgba(0.83, 0.87, 0.92, 0.83)
                } else {
                    Color::WHITE
                },
                ..ImageNode::new(image)
            });
        }
    }
}
