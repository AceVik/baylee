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
        let body = self.node(parent, node);
        self.cmd.entity(body).insert(Pickable::default());
        let background = self.node(
            body,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.),
                left: Val::Px(0.),
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        );
        self.cmd.entity(background).insert(ImageNode {
            image_mode: bevy::ui::widget::NodeImageMode::Stretch,
            color: Color::WHITE.with_alpha(0.90),
            ..ImageNode::new(self.art.plaque.clone())
        });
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
            (79., self.art.portrait(people)),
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
            self.cmd.entity(layer).insert(ImageNode::new(image));
        }
    }
}
