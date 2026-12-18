//! Shared glass edges and flat insets for portraits and item art.

use super::Canvas;
use baylee_client_kit::{glyph, px_fixed, surfaces, tokens};
use baylee_world_protocol::{Item, People, Slot};
use bevy::{
    prelude::*,
    ui::{ColorStop, LinearGradient},
};

pub(crate) use baylee_client_kit::glass::rim;

pub(crate) fn hairline() -> BackgroundGradient {
    BackgroundGradient::from(LinearGradient::to_right(vec![
        ColorStop::percent(tokens::SHEET_EDGE, 0.),
        ColorStop::percent(tokens::SHEET_EDGE.with_alpha(0.04), 100.),
    ]))
}

impl Canvas<'_, '_, '_> {
    /// Lift a full sheet above the smaller plates behind it.
    pub(crate) fn engrave(&mut self, pane: Entity) {
        self.cmd.entity(pane).insert(surfaces::elevation_floating());
    }

    pub(crate) fn portrait(&mut self, parent: Entity, people: People, side: f32) {
        let image = ImageNode::new(self.art.portrait(people));
        self.mount(parent, side, 10., image);
    }

    /// The portrait and the conversation always refer to the same NPC.
    pub(crate) fn speaker_text(&mut self, parent: Entity, id: u16) -> Entity {
        let Some(art) = self.speaker.filter(|portrait| portrait.id == id) else {
            return parent;
        };
        let m = self.kit.m;
        let narrow = self.size.x * 0.48 < m.scaled(400.);
        let side = if narrow { 88. } else { 146. };
        let row = self.row(parent, 14.);
        self.mount(row, side, 9., ImageNode::new(art.image.clone()));
        self.column(row, 8.)
    }

    pub(crate) fn item_art(&mut self, parent: Entity, item: Item, side: f32, available: bool) {
        let mut image = ImageNode::new(self.art.item(item));
        if !available {
            image.color = Color::srgba(0.81, 0.84, 0.88, 0.62);
        }
        let frame = self.mount(parent, side, 5., image);
        let grade = crate::projection::rarity_color(item.rarity());
        self.cmd.entity(frame).insert((
            BorderColor::all(grade.with_alpha(if available { 0.96 } else { 0.51 })),
            BackgroundColor(grade.with_alpha(if available { 0.28 } else { 0.09 })),
        ));
        if !available {
            let m = self.kit.m;
            let seal = self.node(
                frame,
                Node {
                    position_type: PositionType::Absolute,
                    right: m.px(-4.),
                    top: m.px(-4.),
                    width: m.px(22.),
                    height: m.px(22.),
                    border_radius: BorderRadius::MAX,
                    border: UiRect::all(px_fixed(1.)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            );
            self.cmd
                .entity(seal)
                .insert((BackgroundColor(tokens::OPAQUE), rim()));
            self.icon(seal, glyph::LOCK, m.small * 0.88, tokens::SILVER);
        }
    }

    pub(crate) fn empty_slot(&mut self, parent: Entity, slot: Slot, side: f32) {
        let symbol = match slot {
            Slot::Ring | Slot::Cargo => glyph::DIAMOND,
            Slot::Neck => glyph::SUN,
            Slot::Feet => glyph::AWAY,
            Slot::Head => glyph::CROWN,
            Slot::Shoulders => glyph::SHIELD,
        };
        let frame = self.setting(
            parent,
            side,
            BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
        );
        self.icon(frame, symbol, self.kit.m.scaled(side * 0.37), tokens::MUTED);
    }

    fn mount(&mut self, parent: Entity, side: f32, curve: f32, image: ImageNode) -> Entity {
        let radius = BorderRadius::all(self.kit.m.px(curve));
        let frame = self.setting(parent, side, radius);
        self.cmd.spawn((
            image,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                border_radius: radius,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(frame),
        ));
        frame
    }

    fn setting(&mut self, parent: Entity, side: f32, radius: BorderRadius) -> Entity {
        let m = self.kit.m;
        let frame = self.node(
            parent,
            Node {
                width: m.px(side),
                height: m.px(side),
                flex_shrink: 0.,
                padding: UiRect::all(m.px(2.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: radius,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        self.cmd
            .entity(frame)
            .insert((BackgroundColor(tokens::CONTROL), rim()));
        frame
    }
}
